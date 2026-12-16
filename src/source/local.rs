//! In-process footprint source.
//!
//! Runs contract calls through the Soroban host in *recording mode*, the same
//! entry point RPC simulation uses (`invoke_host_function_in_recording_mode`),
//! against an in-memory ledger. The recorded footprint of every call is the
//! footprint a real transaction would declare. Ledger changes are applied after
//! each call so later calls see realistic state.

use crate::footprint::{from_ledger_footprint, TxFootprint};
use crate::scenario::{account, admin_address, Scenario, Step};
use anyhow::{anyhow, bail, Context, Result};
use soroban_env_host::budget::Budget;
use soroban_env_host::e2e_invoke::{
    invoke_host_function_in_recording_mode, RecordingInvocationAuthMode,
};
use soroban_env_host::storage::{EntryWithLiveUntil, SnapshotSource};
use soroban_env_host::xdr::{
    ContractExecutable, ContractIdPreimage, ContractIdPreimageFromAddress, CreateContractArgsV2,
    HostFunction, InvokeContractArgs, LedgerEntry, LedgerKey, Limits, ReadXdr, ScAddress, ScSymbol,
    ScVal, Uint256, WriteXdr,
};
use soroban_env_host::{HostError, LedgerInfo};
use std::collections::HashMap;
use std::rc::Rc;

type State = HashMap<Vec<u8>, EntryWithLiveUntil>;

struct Snapshot(State);

impl SnapshotSource for Snapshot {
    fn get(&self, key: &Rc<LedgerKey>) -> Result<Option<EntryWithLiveUntil>, HostError> {
        let bytes = key.to_xdr(Limits::none()).map_err(|_| {
            HostError::from(soroban_env_host::xdr::ScError::Context(
                soroban_env_host::xdr::ScErrorCode::InternalError,
            ))
        })?;
        Ok(self.0.get(&bytes).cloned())
    }
}

/// An in-memory ledger plus the deployed contract.
pub struct LocalLedger {
    state: State,
    info: LedgerInfo,
    /// Invocations so far, used to derive a fresh PRNG seed for each one.
    invocations: u64,
    pub contract: Option<ScAddress>,
}

pub struct CallResult {
    pub value: ScVal,
    pub footprint: crate::footprint::TxFootprint,
}

impl Default for LocalLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalLedger {
    pub fn new() -> Self {
        Self {
            state: HashMap::new(),
            info: LedgerInfo {
                protocol_version: 30,
                sequence_number: 1000,
                timestamp: 1_700_000_000,
                network_id: [7; 32],
                base_reserve: 5_000_000,
                min_temp_entry_ttl: 16,
                min_persistent_entry_ttl: 4096,
                max_entry_ttl: 6_312_000,
            },
            invocations: 0,
            contract: None,
        }
    }

    fn execute(
        &mut self,
        label: &str,
        user: usize,
        host_fn: HostFunction,
        source: &ScAddress,
    ) -> Result<CallResult> {
        let ScAddress::Account(source_account) = source else {
            bail!("source must be an account");
        };
        let budget = Budget::default();
        let mut diagnostics = Vec::new();
        // A fresh seed per invocation: recorded auth nonces are drawn from it, and
        // a repeated nonce fails the second call that needs the same address.
        self.invocations += 1;
        let mut seed = [0u8; 32];
        seed[..8].copy_from_slice(&self.invocations.to_be_bytes());
        let res = invoke_host_function_in_recording_mode(
            &budget,
            false,
            &host_fn,
            source_account,
            RecordingInvocationAuthMode::recording(false, false),
            self.info.clone(),
            Rc::new(Snapshot(self.state.clone())),
            seed,
            &mut diagnostics,
        )
        .map_err(|e| anyhow!("host error: {e:?}"))?;
        let value = res
            .invoke_result
            .map_err(|e| anyhow!("invocation failed: {e:?}"))?;
        for ch in res.ledger_changes {
            let live_until = ch.ttl_change.as_ref().map(|t| t.new_live_until_ledger);
            if ch.read_only {
                continue;
            }
            match ch.encoded_new_value {
                Some(bytes) => {
                    let entry = LedgerEntry::from_xdr(bytes, Limits::none())?;
                    self.state
                        .insert(ch.encoded_key, (Rc::new(entry), live_until));
                }
                None => {
                    self.state.remove(&ch.encoded_key);
                }
            }
        }
        let footprint = from_ledger_footprint(label, user, &res.resources.footprint)?;
        Ok(CallResult { value, footprint })
    }

    /// Upload the Wasm and create the contract, passing `constructor_args` to
    /// `__constructor`. Returns the contract address.
    pub fn deploy(&mut self, wasm: &[u8], constructor_args: &[ScVal]) -> Result<ScAddress> {
        let deployer = account([0xDE; 32]);
        let up = self
            .execute(
                "upload",
                0,
                HostFunction::UploadContractWasm(
                    wasm.to_vec()
                        .try_into()
                        .map_err(|_| anyhow!("wasm too large"))?,
                ),
                &deployer,
            )
            .context("uploading Wasm (is the file a valid Soroban contract?)")?;
        let ScVal::Bytes(hash) = up.value else {
            bail!("unexpected upload result");
        };
        let hash: [u8; 32] = hash
            .as_slice()
            .try_into()
            .map_err(|_| anyhow!("bad hash"))?;
        let created = self
            .execute(
                "create",
                0,
                HostFunction::CreateContractV2(CreateContractArgsV2 {
                    contract_id_preimage: ContractIdPreimage::Address(
                        ContractIdPreimageFromAddress {
                            address: deployer.clone(),
                            salt: Uint256([1; 32]),
                        },
                    ),
                    executable: ContractExecutable::Wasm(soroban_env_host::xdr::Hash(hash)),
                    constructor_args: constructor_args
                        .to_vec()
                        .try_into()
                        .map_err(|_| anyhow!("too many constructor args"))?,
                }),
                &deployer,
            )
            .context("creating contract (check the `constructor` arguments in the scenario)")?;
        let ScVal::Address(addr) = created.value else {
            bail!("unexpected create result");
        };
        self.contract = Some(addr.clone());
        Ok(addr)
    }

    /// Invoke `step` as synthetic user `user` (`users` in total).
    pub fn call(
        &mut self,
        step: &Step,
        user: usize,
        users: usize,
        as_admin: bool,
    ) -> Result<CallResult> {
        let contract = self
            .contract
            .clone()
            .ok_or_else(|| anyhow!("contract is not deployed"))?;
        let args = step
            .args
            .iter()
            .map(|a| a.resolve(user, users))
            .collect::<Result<Vec<_>>>()?;
        let function_name = ScSymbol(
            step.function
                .as_str()
                .try_into()
                .map_err(|_| anyhow!("function name `{}` too long", step.function))?,
        );
        let host_fn = HostFunction::InvokeContract(InvokeContractArgs {
            contract_address: contract,
            function_name,
            args: args.try_into().map_err(|_| anyhow!("too many args"))?,
        });
        let source = if as_admin {
            admin_address()
        } else {
            crate::scenario::user_address(user)
        };
        self.execute(&step.name, user, host_fn, &source)
            .with_context(|| format!("calling `{}` as user {user}", step.function))
    }
}

/// Deploy `wasm`, run setup, optionally warm up state, then record the
/// footprint of every call for every user.
pub fn record(
    wasm: &[u8],
    scenario: &Scenario,
    users: usize,
    warmup: bool,
) -> Result<Vec<TxFootprint>> {
    if users < 2 {
        bail!("need at least 2 users to measure cross-user conflicts");
    }
    let mut ledger = LocalLedger::new();
    let constructor_args = scenario
        .constructor
        .iter()
        .map(|a| a.resolve(0, users))
        .collect::<Result<Vec<_>>>()?;
    ledger.deploy(wasm, &constructor_args)?;
    for s in &scenario.setup {
        ledger
            .call(s, 0, users, true)
            .context("in scenario `setup`")?;
    }
    if warmup {
        for u in 0..users {
            for c in &scenario.calls {
                ledger.call(c, u, users, false)?;
            }
        }
    }
    let mut out = Vec::new();
    for c in &scenario.calls {
        for u in 0..users {
            let result = ledger.call(c, u, users, false).with_context(|| {
                if warmup {
                    "while measuring after warm-up; a call that cannot repeat needs --no-warmup"
                } else {
                    "while measuring"
                }
            })?;
            out.push(result.footprint);
        }
    }
    Ok(out)
}
