// HarvestFi — Soroban PALUWAGAN (rotating savings) contract
// Each cycle: all N members deposit; the current slot-holder receives the full pot.

#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token, vec, Address, Env, Symbol, Vec,
};

#[contracttype]
pub enum DataKey {
    Admin,
    Members,          // Vec<Address> — ordered payout queue
    CurrentSlot,      // u32 — index of this cycle's recipient
    CycleDeposits,    // Vec<bool> — who paid this round
    DepositAmount,    // i128 — fixed weekly deposit per member (in USDC stroops)
    UsdcToken,        // Address of the USDC contract
    TotalCycles,      // u32 — completed rounds counter
    PoolBalance,      // i128 — live pool balance
}

#[contract]
pub struct HarvestFiContract;

#[contractimpl]
impl HarvestFiContract {

    /// Initialize the cooperative pool.
    /// members: ordered Vec of member addresses (payout queue)
    /// deposit_amount: USDC stroops each member must pay per cycle
    pub fn initialize(
        env:            Env,
        admin:          Address,
        members:        Vec<Address>,
        deposit_amount: i128,
        usdc_token:     Address,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        if members.len() < 2 {
            panic!("need at least 2 members");
        }
        if deposit_amount <= 0 {
            panic!("deposit must be positive");
        }
        let n = members.len() as u32;
        // Build zeroed deposit-tracking vector
        let mut paid: Vec<bool> = vec![&env];
        for _ in 0..n { paid.push_back(false); }

        env.storage().instance().set(&DataKey::Admin,          &admin);
        env.storage().instance().set(&DataKey::Members,        &members);
        env.storage().instance().set(&DataKey::CurrentSlot,    &0_u32);
        env.storage().instance().set(&DataKey::CycleDeposits,  &paid);
        env.storage().instance().set(&DataKey::DepositAmount,  &deposit_amount);
        env.storage().instance().set(&DataKey::UsdcToken,      &usdc_token);
        env.storage().instance().set(&DataKey::TotalCycles,    &0_u32);
        env.storage().instance().set(&DataKey::PoolBalance,    &0_i128);
    }

    /// Member submits their weekly USDC deposit.
    /// Caller must have approved this contract to transfer deposit_amount.
    /// If all members have paid, auto-disbursement fires immediately.
    pub fn deposit(env: Env, caller: Address) {
        caller.require_auth();

        let members: Vec<Address>  = env.storage().instance().get(&DataKey::Members).unwrap();
        let deposit_amount: i128    = env.storage().instance().get(&DataKey::DepositAmount).unwrap();
        let usdc: Address           = env.storage().instance().get(&DataKey::UsdcToken).unwrap();
        let mut paid: Vec<bool>     = env.storage().instance().get(&DataKey::CycleDeposits).unwrap();
        let mut pool: i128          = env.storage().instance().get(&DataKey::PoolBalance).unwrap();

        // Find caller's index in the member list
        let idx = members.iter().position(|m| m == caller)
            .unwrap_or_else(|| panic!("caller is not a member")) as u32;

        if paid.get(idx).unwrap() {
            panic!("already paid this cycle");
        }

        // Pull USDC from member into escrow
        token::Client::new(&env, &usdc)
            .transfer(&caller, &env.current_contract_address(), &deposit_amount);

        paid.set(idx, true);
        pool += deposit_amount;
        env.storage().instance().set(&DataKey::CycleDeposits, &paid);
        env.storage().instance().set(&DataKey::PoolBalance,   &pool);

        // Check if all members have paid — if so, auto-disburse
        let all_paid = paid.iter().all(|p| p);
        if all_paid {
            HarvestFiContract::disburse_pool(env);
        }
    }

    /// Internal: release full pool to the current slot holder, advance slot.
    /// Called automatically when all deposits arrive, or manually by admin
    /// (for testing / edge-case recovery).
    pub fn disburse_pool(env: Env) {
        let members: Vec<Address> = env.storage().instance().get(&DataKey::Members).unwrap();
        let slot: u32              = env.storage().instance().get(&DataKey::CurrentSlot).unwrap();
        let usdc: Address         = env.storage().instance().get(&DataKey::UsdcToken).unwrap();
        let pool: i128             = env.storage().instance().get(&DataKey::PoolBalance).unwrap();
        let cycles: u32            = env.storage().instance().get(&DataKey::TotalCycles).unwrap();

        let recipient = members.get(slot).unwrap();

        // Transfer entire pool to this cycle's winner
        token::Client::new(&env, &usdc)
            .transfer(&env.current_contract_address(), &recipient, &pool);

        // Reset for next cycle
        let n = members.len() as u32;
        let mut fresh: Vec<bool> = vec![&env];
        for _ in 0..n { fresh.push_back(false); }

        env.storage().instance().set(&DataKey::CycleDeposits, &fresh);
        env.storage().instance().set(&DataKey::PoolBalance,   &0_i128);
        env.storage().instance().set(&DataKey::CurrentSlot,   &((slot + 1) % n));
        env.storage().instance().set(&DataKey::TotalCycles,   &(cycles + 1));
    }

    /// Admin can clawback a delinquent member's slot (compliance / missed payment).
    pub fn remove_member(env: Env, admin: Address, member: Address) {
        admin.require_auth();
        let stored_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if admin != stored_admin { panic!("unauthorized"); }

        let mut members: Vec<Address> = env.storage().instance().get(&DataKey::Members).unwrap();
        let idx = members.iter().position(|m| m == member)
            .unwrap_or_else(|| panic!("member not found"));
        members.remove(idx as u32);
        env.storage().instance().set(&DataKey::Members, &members);
    }

    /// Read-only: current pool balance, slot, and cycle count
    pub fn pool_status(env: Env) -> (i128, u32, u32) {
        let pool   = env.storage().instance().get(&DataKey::PoolBalance).unwrap_or(0);
        let slot   = env.storage().instance().get(&DataKey::CurrentSlot).unwrap_or(0);
        let cycles = env.storage().instance().get(&DataKey::TotalCycles).unwrap_or(0);
        (pool, slot, cycles)
    }
}