//! Footprint types and ledger key decoding.

use serde::Serialize;
use soroban_env_host::xdr::{
    ContractDataDurability, LedgerFootprint, LedgerKey, Limits, ScAddress, ScVal, WriteXdr,
};

/// Storage class of a ledger key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyKind {
    /// The contract instance entry (shared by every call to the contract).
    Instance,
    Persistent,
    Temporary,
    ContractCode,
    Account,
    Trustline,
    Other,
}

impl KeyKind {
    pub fn label(self) -> &'static str {
        match self {
            KeyKind::Instance => "instance",
            KeyKind::Persistent => "persistent",
            KeyKind::Temporary => "temporary",
            KeyKind::ContractCode => "code",
            KeyKind::Account => "account",
            KeyKind::Trustline => "trustline",
            KeyKind::Other => "other",
        }
    }
}

/// A decoded ledger key. `id` is the hex of the key XDR and is the identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Key {
    pub id: String,
    pub kind: KeyKind,
    pub display: String,
}

/// The footprint of one transaction.
#[derive(Debug, Clone, Serialize)]
pub struct TxFootprint {
    /// Scenario call label, for example `increment`.
    pub label: String,
    /// Synthetic user index. Transactions of the same user never form edges.
    pub user: usize,
    pub read_only: Vec<Key>,
    pub read_write: Vec<Key>,
}

impl TxFootprint {
    pub fn writes(&self, id: &str) -> bool {
        self.read_write.iter().any(|k| k.id == id)
    }
}

/// Decode a recorded ledger footprint into keys.
pub fn from_ledger_footprint(
    label: &str,
    user: usize,
    fp: &LedgerFootprint,
) -> anyhow::Result<TxFootprint> {
    let conv =
        |keys: &[LedgerKey]| -> anyhow::Result<Vec<Key>> { keys.iter().map(decode_key).collect() };
    Ok(TxFootprint {
        label: label.to_string(),
        user,
        read_only: conv(fp.read_only.as_slice())?,
        read_write: conv(fp.read_write.as_slice())?,
    })
}

pub fn decode_key(key: &LedgerKey) -> anyhow::Result<Key> {
    let id = hex::encode(key.to_xdr(Limits::none())?);
    let (kind, display) = match key {
        LedgerKey::ContractData(cd) => match (&cd.key, cd.durability) {
            (ScVal::LedgerKeyContractInstance, _) => (KeyKind::Instance, "instance".to_string()),
            (k, ContractDataDurability::Persistent) => (KeyKind::Persistent, format_scval(k)),
            (k, ContractDataDurability::Temporary) => (KeyKind::Temporary, format_scval(k)),
        },
        LedgerKey::ContractCode(c) => {
            let h = hex::encode(c.hash.0);
            (KeyKind::ContractCode, format!("code:{}", &h[..8]))
        }
        LedgerKey::Account(a) => {
            let soroban_env_host::xdr::PublicKey::PublicKeyTypeEd25519(k) = &a.account_id.0;
            (
                KeyKind::Account,
                format!(
                    "account:{}",
                    shorten(&stellar_strkey::ed25519::PublicKey(k.0).to_string())
                ),
            )
        }
        LedgerKey::Trustline(t) => {
            let soroban_env_host::xdr::PublicKey::PublicKeyTypeEd25519(k) = &t.account_id.0;
            let owner = stellar_strkey::ed25519::PublicKey(k.0).to_string();
            (KeyKind::Trustline, format!("trustline:{}", shorten(&owner)))
        }
        _ => (KeyKind::Other, "other".to_string()),
    };
    Ok(Key { id, kind, display })
}

/// Shorten a long strkey to `GABCD...WXYZ`.
pub fn shorten(s: &str) -> String {
    if s.len() > 12 {
        format!("{}...{}", &s[..5], &s[s.len() - 4..])
    } else {
        s.to_string()
    }
}

/// Human readable address.
pub fn format_address(a: &ScAddress) -> String {
    match a {
        ScAddress::Account(soroban_env_host::xdr::AccountId(
            soroban_env_host::xdr::PublicKey::PublicKeyTypeEd25519(k),
        )) => shorten(&stellar_strkey::ed25519::PublicKey(k.0).to_string()),
        ScAddress::Contract(c) => shorten(&stellar_strkey::Contract(c.0 .0).to_string()),
        other => format!("{other:?}"),
    }
}

/// Compact formatting of a storage key value. `Vec[Symbol(Balance), addr]` becomes
/// `Balance(GABCD...WXYZ)`, matching how `#[contracttype]` enum keys are encoded.
pub fn format_scval(v: &ScVal) -> String {
    match v {
        ScVal::Bool(b) => b.to_string(),
        ScVal::Void => "()".to_string(),
        ScVal::U32(n) => n.to_string(),
        ScVal::I32(n) => n.to_string(),
        ScVal::U64(n) => n.to_string(),
        ScVal::I64(n) => n.to_string(),
        ScVal::U128(p) => (((p.hi as u128) << 64) | p.lo as u128).to_string(),
        ScVal::I128(p) => (((p.hi as i128) << 64) | p.lo as i128).to_string(),
        ScVal::Symbol(s) => s.to_utf8_string_lossy(),
        ScVal::String(s) => format!("{:?}", s.to_utf8_string_lossy()),
        ScVal::Bytes(b) => format!("0x{}", hex::encode(b.as_slice())),
        ScVal::Address(a) => format_address(a),
        ScVal::Vec(Some(items)) => {
            let items = items.as_slice();
            match items.split_first() {
                Some((ScVal::Symbol(name), rest)) => {
                    let name = name.to_utf8_string_lossy();
                    if rest.is_empty() {
                        name
                    } else {
                        let args: Vec<_> = rest.iter().map(format_scval).collect();
                        format!("{name}({})", args.join(", "))
                    }
                }
                _ => {
                    let args: Vec<_> = items.iter().map(format_scval).collect();
                    format!("[{}]", args.join(", "))
                }
            }
        }
        ScVal::Vec(None) => "[]".to_string(),
        ScVal::Map(_) => "{...}".to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_env_host::xdr::{ScSymbol, ScVec};

    #[test]
    fn formats_contracttype_enum_keys() {
        let sym = |s: &str| ScVal::Symbol(ScSymbol(s.try_into().unwrap()));
        let key = ScVal::Vec(Some(ScVec(
            vec![sym("Shard"), ScVal::U32(7)].try_into().unwrap(),
        )));
        assert_eq!(format_scval(&key), "Shard(7)");
        let unit = ScVal::Vec(Some(ScVec(vec![sym("Total")].try_into().unwrap())));
        assert_eq!(format_scval(&unit), "Total");
    }
}
