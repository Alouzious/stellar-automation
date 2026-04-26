#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, Map, Vec, Symbol, symbol_short,
    token,
};

// ── Storage Keys ─────────────────────────────────────────────────────────────

const ADMIN: Symbol = symbol_short!("ADMIN");
const RULES: Symbol = symbol_short!("RULES");
const PAUSED: Symbol = symbol_short!("PAUSED");
const SPEND_CAP: Symbol = symbol_short!("SPCAP");
const OPERATORS: Symbol = symbol_short!("OPS");

// ── Data Types ────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug)]
pub struct SpendCap {
    /// Max XLM (in stroops) that can be spent per execution
    pub per_tx_max: i128,
    /// Max XLM (in stroops) that can be spent per day
    pub daily_max: i128,
    /// Total spent today (in stroops)
    pub daily_spent: i128,
    /// Ledger sequence when daily window resets
    pub window_reset_ledger: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct RuleEntry {
    pub rule_id: Symbol,
    pub enabled: bool,
    pub trigger_type: Symbol,
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct AutomationWallet;

#[contractimpl]
impl AutomationWallet {

    // ── Init ────────────────────────────────────────────────────────────────

    /// Initialize the contract with an admin address
    pub fn initialize(env: Env, admin: Address) {
        assert!(
            !env.storage().instance().has(&ADMIN),
            "already initialized"
        );
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&PAUSED, &false);

        // Default spend cap: 10 XLM per tx, 100 XLM per day
        let cap = SpendCap {
            per_tx_max: 100_000_000,   // 10 XLM in stroops
            daily_max: 1_000_000_000,  // 100 XLM in stroops
            daily_spent: 0,
            window_reset_ledger: env.ledger().sequence(),
        };
        env.storage().instance().set(&SPEND_CAP, &cap);
    }

    // ── Admin ────────────────────────────────────────────────────────────────

    pub fn get_admin(env: Env) -> Address {
        env.storage().instance().get(&ADMIN).unwrap()
    }

    pub fn pause(env: Env, caller: Address) {
        caller.require_auth();
        Self::require_admin(&env, &caller);
        env.storage().instance().set(&PAUSED, &true);
    }

    pub fn unpause(env: Env, caller: Address) {
        caller.require_auth();
        Self::require_admin(&env, &caller);
        env.storage().instance().set(&PAUSED, &false);
    }

    pub fn is_paused(env: Env) -> bool {
        env.storage().instance().get(&PAUSED).unwrap_or(false)
    }

    // ── Operators ────────────────────────────────────────────────────────────

    /// Add an operator address (your backend engine)
    pub fn add_operator(env: Env, caller: Address, operator: Address) {
        caller.require_auth();
        Self::require_admin(&env, &caller);

        let mut ops: Vec<Address> = env
            .storage()
            .instance()
            .get(&OPERATORS)
            .unwrap_or(Vec::new(&env));

        ops.push_back(operator);
        env.storage().instance().set(&OPERATORS, &ops);
    }

    pub fn is_operator(env: Env, address: Address) -> bool {
        let ops: Vec<Address> = env
            .storage()
            .instance()
            .get(&OPERATORS)
            .unwrap_or(Vec::new(&env));

        ops.contains(address)
    }

    // ── Spend Cap ────────────────────────────────────────────────────────────

    pub fn set_spend_cap(
        env: Env,
        caller: Address,
        per_tx_max: i128,
        daily_max: i128,
    ) {
        caller.require_auth();
        Self::require_admin(&env, &caller);

        let mut cap: SpendCap = env
            .storage()
            .instance()
            .get(&SPEND_CAP)
            .unwrap();

        cap.per_tx_max = per_tx_max;
        cap.daily_max = daily_max;
        env.storage().instance().set(&SPEND_CAP, &cap);
    }

    pub fn get_spend_cap(env: Env) -> SpendCap {
        env.storage().instance().get(&SPEND_CAP).unwrap()
    }

    // ── Execute Payment ──────────────────────────────────────────────────────

    /// Execute a payment — called by your backend engine operator
    pub fn execute_payment(
        env: Env,
        operator: Address,
        token_address: Address,
        to: Address,
        amount: i128,
        rule_id: Symbol,
    ) {
        operator.require_auth();
        Self::require_operator(&env, &operator);
        Self::require_not_paused(&env);
        Self::check_spend_cap(&env, amount);

        // Transfer tokens
        let token_client = token::Client::new(&env, &token_address);
        let contract_address = env.current_contract_address();
        token_client.transfer(&contract_address, &to, &amount);

        // Update daily spend tracking
        let mut cap: SpendCap = env.storage().instance().get(&SPEND_CAP).unwrap();
        cap.daily_spent += amount;
        env.storage().instance().set(&SPEND_CAP, &cap);

        // Emit event
        env.events().publish(
            (symbol_short!("EXEC"), rule_id),
            (to, amount),
        );
    }

    // ── Rules ────────────────────────────────────────────────────────────────

    pub fn register_rule(
        env: Env,
        caller: Address,
        rule_id: Symbol,
        trigger_type: Symbol,
    ) {
        caller.require_auth();
        Self::require_admin_or_operator(&env, &caller);

        let entry = RuleEntry {
            rule_id: rule_id.clone(),
            enabled: true,
            trigger_type,
        };

        let mut rules: Map<Symbol, RuleEntry> = env
            .storage()
            .persistent()
            .get(&RULES)
            .unwrap_or(Map::new(&env));

        rules.set(rule_id, entry);
        env.storage().persistent().set(&RULES, &rules);
    }

    pub fn disable_rule(env: Env, caller: Address, rule_id: Symbol) {
        caller.require_auth();
        Self::require_admin_or_operator(&env, &caller);

        let mut rules: Map<Symbol, RuleEntry> = env
            .storage()
            .persistent()
            .get(&RULES)
            .unwrap_or(Map::new(&env));

        if let Some(mut entry) = rules.get(rule_id.clone()) {
            entry.enabled = false;
            rules.set(rule_id, entry);
            env.storage().persistent().set(&RULES, &rules);
        }
    }

    pub fn is_rule_enabled(env: Env, rule_id: Symbol) -> bool {
        let rules: Map<Symbol, RuleEntry> = env
            .storage()
            .persistent()
            .get(&RULES)
            .unwrap_or(Map::new(&env));

        rules
            .get(rule_id)
            .map(|r| r.enabled)
            .unwrap_or(false)
    }

    // ── Internal Helpers ─────────────────────────────────────────────────────

    fn require_admin(env: &Env, caller: &Address) {
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        assert!(caller == &admin, "not admin");
    }

    fn require_operator(env: &Env, caller: &Address) {
        let ops: Vec<Address> = env
            .storage()
            .instance()
            .get(&OPERATORS)
            .unwrap_or(Vec::new(env));
        assert!(ops.contains(caller.clone()), "not operator");
    }

    fn require_admin_or_operator(env: &Env, caller: &Address) {
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        if caller == &admin {
            return;
        }
        Self::require_operator(env, caller);
    }

    fn require_not_paused(env: &Env) {
        let paused: bool = env
            .storage()
            .instance()
            .get(&PAUSED)
            .unwrap_or(false);
        assert!(!paused, "contract is paused");
    }

    fn check_spend_cap(env: &Env, amount: i128) {
        let mut cap: SpendCap = env.storage().instance().get(&SPEND_CAP).unwrap();

        // Reset daily window every ~17280 ledgers (~24hrs at 5s per ledger)
        let current_ledger = env.ledger().sequence();
        if current_ledger > cap.window_reset_ledger + 17280 {
            cap.daily_spent = 0;
            cap.window_reset_ledger = current_ledger;
            env.storage().instance().set(&SPEND_CAP, &cap);
        }

        assert!(amount <= cap.per_tx_max, "exceeds per-tx spend cap");
        assert!(
            cap.daily_spent + amount <= cap.daily_max,
            "exceeds daily spend cap"
        );
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn test_initialize() {
        let env = Env::default();
        let contract_id = env.register_contract(None, AutomationWallet);
        let client = AutomationWalletClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin);

        assert_eq!(client.get_admin(), admin);
        assert_eq!(client.is_paused(), false);
    }

    #[test]
    fn test_pause_unpause() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, AutomationWallet);
        let client = AutomationWalletClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin);

        client.pause(&admin);
        assert_eq!(client.is_paused(), true);

        client.unpause(&admin);
        assert_eq!(client.is_paused(), false);
    }

    #[test]
    fn test_add_operator() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, AutomationWallet);
        let client = AutomationWalletClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let operator = Address::generate(&env);
        client.initialize(&admin);

        client.add_operator(&admin, &operator);
        assert_eq!(client.is_operator(&operator), true);
    }

    #[test]
    fn test_spend_cap() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, AutomationWallet);
        let client = AutomationWalletClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin);

        let cap = client.get_spend_cap();
        assert_eq!(cap.per_tx_max, 100_000_000);
        assert_eq!(cap.daily_max, 1_000_000_000);
    }
}
