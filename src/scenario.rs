//! Scenario YAML: calls instantiated for many synthetic users.
//!
//! ```yaml
//! constructor: ["$admin"]  # optional `__constructor` arguments
//! setup:                 # optional, run once as the admin, not analyzed
//!   - function: init
//!     args: ["$admin"]
//! calls:
//!   - name: increment    # optional label, defaults to the function name
//!     function: increment
//!     args: ["$user"]
//! ```
//!
//! Argument encoding: `"$user"` the current synthetic user, `"$peer"` a recipient
//! account paired with that user (never a sender itself), `"$admin"` a fixed
//! admin address, a plain integer is a `u32`, a plain
//! boolean is a `bool`, a plain string is a `Symbol`, a list is a `Vec`. Typed
//! forms: `{u32: 1}`, `{i32: -1}`, `{u64: 1}`, `{i64: 1}`, `{u128: "1"}`,
//! `{i128: "1"}`, `{symbol: "a"}`, `{string: "text"}`, `{bool: true}`,
//! `{bytes: "00ff"}`, `{address: "G..."}` and `{address: "C..."}`.

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;
use serde_yaml_ng::Value;
use sha2::{Digest, Sha256};
use soroban_env_host::xdr::{
    AccountId, ContractId, Hash, Int128Parts, PublicKey, ScAddress, ScBytes, ScString, ScSymbol,
    ScVal, ScVec, StringM, UInt128Parts, Uint256,
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawScenario {
    #[serde(default)]
    constructor: Vec<Value>,
    #[serde(default)]
    setup: Vec<RawStep>,
    calls: Vec<RawStep>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    function: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    args: Vec<Value>,
}

/// An argument that may depend on the synthetic user.
#[derive(Debug, Clone)]
pub enum Arg {
    User,
    Peer,
    Admin,
    Val(ScVal),
    Vec(Vec<Arg>),
}

#[derive(Debug, Clone)]
pub struct Step {
    pub name: String,
    pub function: String,
    pub args: Vec<Arg>,
}

#[derive(Debug, Clone)]
pub struct Scenario {
    /// Arguments for the contract's `__constructor`, empty if it has none.
    pub constructor: Vec<Arg>,
    pub setup: Vec<Step>,
    pub calls: Vec<Step>,
}

/// Deterministic synthetic account for index `i`.
///
/// The key is a SHA-256 digest so addresses are spread like real keys. Sequential
/// keys would hide collisions in contracts that shard storage by address.
pub fn user_address(i: usize) -> ScAddress {
    let mut h = Sha256::new();
    h.update(b"parallax-user");
    h.update((i as u64).to_be_bytes());
    account(h.finalize().into())
}

pub fn admin_address() -> ScAddress {
    account([0xAD; 32])
}

pub fn account(k: [u8; 32]) -> ScAddress {
    ScAddress::Account(AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(k))))
}

impl Arg {
    fn uses_user(&self) -> bool {
        match self {
            Arg::User | Arg::Peer => true,
            Arg::Vec(items) => items.iter().any(Arg::uses_user),
            Arg::Admin | Arg::Val(_) => false,
        }
    }

    /// Concrete value for user `user` out of `users`.
    pub fn resolve(&self, user: usize, users: usize) -> Result<ScVal> {
        Ok(match self {
            Arg::User => ScVal::Address(user_address(user)),
            Arg::Peer => ScVal::Address(user_address(users + user)),
            Arg::Admin => ScVal::Address(admin_address()),
            Arg::Val(v) => v.clone(),
            Arg::Vec(items) => {
                let vals = items
                    .iter()
                    .map(|a| a.resolve(user, users))
                    .collect::<Result<Vec<_>>>()?;
                ScVal::Vec(Some(ScVec(
                    vals.try_into().map_err(|_| anyhow!("vec too long"))?,
                )))
            }
        })
    }
}

impl Scenario {
    pub fn from_yaml(text: &str) -> Result<Self> {
        let raw: RawScenario = serde_yaml_ng::from_str(text).context("invalid scenario YAML")?;
        if raw.calls.is_empty() {
            bail!("scenario needs at least one entry under `calls`");
        }
        let conv = |steps: Vec<RawStep>| -> Result<Vec<Step>> {
            steps
                .into_iter()
                .map(|s| {
                    let args = s
                        .args
                        .iter()
                        .map(parse_arg)
                        .collect::<Result<Vec<_>>>()
                        .with_context(|| format!("in arguments of `{}`", s.function))?;
                    Ok(Step {
                        name: s.name.unwrap_or_else(|| s.function.clone()),
                        function: s.function,
                        args,
                    })
                })
                .collect()
        };
        let calls = conv(raw.calls)?;
        let mut names: Vec<&str> = calls.iter().map(|c| c.name.as_str()).collect();
        names.sort();
        if let Some(w) = names.windows(2).find(|w| w[0] == w[1]) {
            bail!("duplicate call name `{}`; set a unique `name`", w[0]);
        }
        let constructor = raw
            .constructor
            .iter()
            .map(parse_arg)
            .collect::<Result<Vec<_>>>()
            .context("in `constructor`")?;
        if constructor.iter().any(Arg::uses_user) {
            bail!("`constructor` cannot use $user or $peer");
        }
        Ok(Scenario {
            constructor,
            setup: conv(raw.setup)?,
            calls,
        })
    }
}

fn symbol(s: &str) -> Result<ScVal> {
    let sym: StringM<32> = s
        .try_into()
        .map_err(|_| anyhow!("`{s}` is not a valid symbol (max 32 chars)"))?;
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        bail!("`{s}` is not a valid symbol (use a-z, A-Z, 0-9, _)");
    }
    Ok(ScVal::Symbol(ScSymbol(sym)))
}

fn parse_address(s: &str) -> Result<ScAddress> {
    match stellar_strkey::Strkey::from_string(s).map_err(|e| anyhow!("bad address `{s}`: {e}"))? {
        stellar_strkey::Strkey::PublicKeyEd25519(k) => Ok(account(k.0)),
        stellar_strkey::Strkey::Contract(c) => Ok(ScAddress::Contract(ContractId(Hash(c.0)))),
        _ => bail!("unsupported address type `{s}`"),
    }
}

fn num_u128(v: &Value) -> Result<u128> {
    match v {
        Value::Number(n) => n
            .as_u64()
            .map(u128::from)
            .ok_or_else(|| anyhow!("not a u128")),
        Value::String(s) => s.parse().map_err(|_| anyhow!("not a u128: {s}")),
        _ => bail!("expected a number or numeric string"),
    }
}

fn num_i128(v: &Value) -> Result<i128> {
    match v {
        Value::Number(n) => n
            .as_i64()
            .map(i128::from)
            .ok_or_else(|| anyhow!("not an i128")),
        Value::String(s) => s.parse().map_err(|_| anyhow!("not an i128: {s}")),
        _ => bail!("expected a number or numeric string"),
    }
}

pub fn parse_arg(v: &Value) -> Result<Arg> {
    Ok(match v {
        Value::Bool(b) => Arg::Val(ScVal::Bool(*b)),
        Value::Number(n) => {
            let n = n
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| {
                    anyhow!("plain integers must fit u32; use a typed form like {{i128: 5}}")
                })?;
            Arg::Val(ScVal::U32(n))
        }
        Value::String(s) => match s.as_str() {
            "$user" => Arg::User,
            "$peer" => Arg::Peer,
            "$admin" => Arg::Admin,
            s if s.starts_with('$') => {
                bail!("unknown placeholder `{s}` (use $user, $peer, $admin)")
            }
            s => Arg::Val(symbol(s)?),
        },
        Value::Sequence(items) => Arg::Vec(items.iter().map(parse_arg).collect::<Result<_>>()?),
        Value::Mapping(m) if m.len() == 1 => {
            let (k, val) = m
                .iter()
                .next()
                .ok_or_else(|| anyhow!("empty type tag mapping"))?;
            let tag = k
                .as_str()
                .ok_or_else(|| anyhow!("type tag must be a string"))?;
            let text = || {
                val.as_str()
                    .ok_or_else(|| anyhow!("`{tag}` expects a string"))
            };
            Arg::Val(match tag {
                "u32" => ScVal::U32(num_u128(val)?.try_into()?),
                "i32" => ScVal::I32(num_i128(val)?.try_into()?),
                "u64" => ScVal::U64(num_u128(val)?.try_into()?),
                "i64" => ScVal::I64(num_i128(val)?.try_into()?),
                "u128" => {
                    let n = num_u128(val)?;
                    ScVal::U128(UInt128Parts {
                        hi: (n >> 64) as u64,
                        lo: n as u64,
                    })
                }
                "i128" => {
                    let n = num_i128(val)?;
                    ScVal::I128(Int128Parts {
                        hi: (n >> 64) as i64,
                        lo: n as u64,
                    })
                }
                "bool" => ScVal::Bool(
                    val.as_bool()
                        .ok_or_else(|| anyhow!("`bool` expects true/false"))?,
                ),
                "symbol" => symbol(text()?)?,
                "string" => ScVal::String(ScString(
                    text()?.try_into().map_err(|_| anyhow!("string too long"))?,
                )),
                "bytes" => ScVal::Bytes(ScBytes(
                    hex::decode(text()?)?
                        .try_into()
                        .map_err(|_| anyhow!("bytes too long"))?,
                )),
                "address" => ScVal::Address(parse_address(text()?)?),
                other => bail!("unknown type tag `{other}`"),
            })
        }
        other => bail!("unsupported argument: {other:?}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scenario() {
        let s = Scenario::from_yaml(
            "setup:\n  - function: init\n    args: ['$admin']\ncalls:\n  - function: inc\n    args: ['$user', 5, {i128: '-7'}, [a, true]]\n",
        )
        .unwrap();
        assert_eq!(s.setup.len(), 1);
        assert_eq!(s.calls[0].name, "inc");
        let v = s.calls[0].args[2].resolve(0, 2).unwrap();
        assert!(matches!(v, ScVal::I128(p) if p.hi == -1 && p.lo == (-7i128) as u64));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(Scenario::from_yaml("calls: []").is_err());
        assert!(Scenario::from_yaml("calls:\n  - function: f\n    args: ['$nobody']").is_err());
        assert!(Scenario::from_yaml("calls:\n  - function: f\n    args: [99999999999]").is_err());
        assert!(Scenario::from_yaml("calls:\n  - function: f\n  - function: f").is_err());
    }

    #[test]
    fn users_are_distinct() {
        assert_ne!(user_address(0), user_address(1));
        assert_ne!(user_address(0), admin_address());
    }

    #[test]
    fn peers_are_never_senders() {
        for u in 0..4 {
            let ScVal::Address(peer) = Arg::Peer.resolve(u, 4).unwrap() else {
                panic!("peer is an address")
            };
            assert!((0..4).all(|s| user_address(s) != peer));
        }
    }

    #[test]
    fn constructor_rejects_user_placeholders_and_unknown_fields() {
        let bad = "constructor: [['$user']]\ncalls:\n  - function: f\n";
        assert!(Scenario::from_yaml(bad).is_err());
        assert!(Scenario::from_yaml("call:\n  - function: f\ncalls:\n  - function: f\n").is_err());
    }
}
