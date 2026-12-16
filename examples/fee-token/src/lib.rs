#![no_std]
//! A minimal balance ledger showing both sides: `transfer` only touches the two
//! parties' keys and runs in parallel, `mint` also writes one global
//! `TotalSupply` key and cannot. Not a real token; do not use it in production.
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub enum DataKey {
    Admin,
    TotalSupply,
    Balance(Address),
}

#[contract]
pub struct FeeToken;

fn balance(env: &Env, who: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Balance(who.clone()))
        .unwrap_or(0)
}

fn set_balance(env: &Env, who: &Address, amount: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::Balance(who.clone()), &amount);
}

#[contractimpl]
impl FeeToken {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Admin-only. Reads instance storage and writes the global supply.
    pub fn mint(env: Env, to: Address, amount: i128) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        assert!(amount > 0, "amount must be positive");
        set_balance(&env, &to, balance(&env, &to) + amount);
        let supply: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&DataKey::TotalSupply, &(supply + amount));
    }

    /// Touches only the sender's and recipient's balances.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let from_balance = balance(&env, &from);
        assert!(amount > 0 && from_balance >= amount, "insufficient balance");
        set_balance(&env, &from, from_balance - amount);
        set_balance(&env, &to, balance(&env, &to) + amount);
    }
}
