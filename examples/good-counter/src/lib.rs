#![no_std]
//! Parallel-friendly counter: a per-user persistent counter plus a total that is
//! sharded into 64 persistent buckets chosen from the user's address.
use soroban_sdk::{contract, contractimpl, contracttype, xdr::ToXdr, Address, Env};

const SHARDS: u32 = 64;

#[contracttype]
pub enum DataKey {
    Count(Address),
    Shard(u32),
}

#[contract]
pub struct GoodCounter;

fn shard_of(env: &Env, user: &Address) -> u32 {
    let b = user.clone().to_xdr(env);
    b.get(b.len() - 1).unwrap_or(0) as u32 % SHARDS
}

#[contractimpl]
impl GoodCounter {
    /// Increment the caller's own counter and one shard of the total.
    pub fn increment(env: Env, user: Address) -> u32 {
        user.require_auth();
        let key = DataKey::Count(user.clone());
        let n: u32 = env.storage().persistent().get(&key).unwrap_or(0) + 1;
        env.storage().persistent().set(&key, &n);
        let shard = DataKey::Shard(shard_of(&env, &user));
        let s: u32 = env.storage().persistent().get(&shard).unwrap_or(0) + 1;
        env.storage().persistent().set(&shard, &s);
        n
    }

    /// Total across all shards (aggregate on read).
    pub fn total(env: Env) -> u32 {
        (0..SHARDS)
            .map(|i| {
                env.storage()
                    .persistent()
                    .get(&DataKey::Shard(i))
                    .unwrap_or(0u32)
            })
            .sum()
    }
}
