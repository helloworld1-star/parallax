#![no_std]
//! Anti-pattern: every call writes instance storage, so all calls conflict.
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env};

#[contract]
pub struct BadCounter;

#[contractimpl]
impl BadCounter {
    /// Increment the global counter. Writes the contract instance entry.
    pub fn increment(env: Env, user: Address) -> u32 {
        user.require_auth();
        let key = symbol_short!("COUNT");
        let n: u32 = env.storage().instance().get(&key).unwrap_or(0) + 1;
        env.storage().instance().set(&key, &n);
        n
    }
}
