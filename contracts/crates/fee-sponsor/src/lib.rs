#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, Symbol, symbol_short, Vec,
};

const ADMIN: Symbol = symbol_short!("ADMIN");
const SPONSORED: Symbol = symbol_short!("SPONS");
const MAX_FEE: Symbol = symbol_short!("MAXFEE");

#[contracttype]
#[derive(Clone, Debug)]
pub struct SponsorConfig {
    /// Max fee in stroops this contract will cover per tx
    pub max_fee_stroops: i128,
    /// Total fees sponsored so far
    pub total_sponsored: i128,
}

#[contract]
pub struct FeeSponsor;

#[contractimpl]
impl FeeSponsor {

    pub fn initialize(env: Env, admin: Address, max_fee_stroops: i128) {
        assert!(
            !env.storage().instance().has(&ADMIN),
            "already initialized"
        );
        env.storage().instance().set(&ADMIN, &admin);

        let config = SponsorConfig {
            max_fee_stroops,
            total_sponsored: 0,
        };
        env.storage().instance().set(&MAX_FEE, &config);
    }

    pub fn add_sponsored_address(env: Env, caller: Address, address: Address) {
        caller.require_auth();
        Self::require_admin(&env, &caller);

        let mut sponsored: Vec<Address> = env
            .storage()
            .instance()
            .get(&SPONSORED)
            .unwrap_or(Vec::new(&env));

        sponsored.push_back(address);
        env.storage().instance().set(&SPONSORED, &sponsored);
    }

    pub fn is_sponsored(env: Env, address: Address) -> bool {
        let sponsored: Vec<Address> = env
            .storage()
            .instance()
            .get(&SPONSORED)
            .unwrap_or(Vec::new(&env));
        sponsored.contains(address)
    }

    pub fn get_config(env: Env) -> SponsorConfig {
        env.storage().instance().get(&MAX_FEE).unwrap()
    }

    pub fn record_sponsorship(env: Env, operator: Address, fee_amount: i128) {
        operator.require_auth();
        Self::require_admin(&env, &operator);

        let mut config: SponsorConfig = env.storage().instance().get(&MAX_FEE).unwrap();
        assert!(fee_amount <= config.max_fee_stroops, "fee exceeds max");

        config.total_sponsored += fee_amount;
        env.storage().instance().set(&MAX_FEE, &config);

        env.events().publish(
            (symbol_short!("SPONS"), symbol_short!("FEE")),
            fee_amount,
        );
    }

    fn require_admin(env: &Env, caller: &Address) {
        let admin: Address = env.storage().instance().get(&ADMIN).unwrap();
        assert!(caller == &admin, "not admin");
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn test_initialize() {
        let env = Env::default();
        let contract_id = env.register_contract(None, FeeSponsor);
        let client = FeeSponsorClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        client.initialize(&admin, &1000);

        let config = client.get_config();
        assert_eq!(config.max_fee_stroops, 1000);
        assert_eq!(config.total_sponsored, 0);
    }

    #[test]
    fn test_sponsored_address() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register_contract(None, FeeSponsor);
        let client = FeeSponsorClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let user = Address::generate(&env);
        client.initialize(&admin, &1000);

        client.add_sponsored_address(&admin, &user);
        assert_eq!(client.is_sponsored(&user), true);
    }
}
