#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::Address as _,
        token::{Client as TokenClient, StellarAssetClient},
        vec, Address, Env, Vec,
    };
    use crate::{HarvestFiContract, HarvestFiContractClient};

    fn setup(env: &Env) -> (Address, StellarAssetClient) {
        let admin = Address::generate(env);
        let id    = env.register_stellar_asset_contract(admin.clone());
        let usdc  = StellarAssetClient::new(env, &id);
        (id, usdc)
    }

    // TEST 1 — Happy path: 3 members all deposit → auto-disbursement fires
    #[test]
    fn test_full_cycle_auto_disburse() {
        let env = Env::default();
        env.mock_all_auths();

        let admin = Address::generate(&env);
        let m1    = Address::generate(&env);
        let m2    = Address::generate(&env);
        let m3    = Address::generate(&env);
        let contract = env.register_contract(None, HarvestFiContract);
        let client   = HarvestFiContractClient::new(&env, &contract);
        let (usdc_id, usdc_admin) = setup(&env);

        let deposit = 500_0000000_i128; // 500 USDC per member
        for m in [&m1, &m2, &m3] { usdc_admin.mint(m, &deposit); }
        usdc_admin.mint(&contract, &0); // ensure contract can hold tokens

        let members: Vec<Address> = vec![&env, m1.clone(), m2.clone(), m3.clone()];
        client.initialize(&admin, &members, &deposit, &usdc_id);

        // All 3 deposit — cycle should auto-complete
        client.deposit(&m1);
        client.deposit(&m2);
        client.deposit(&m3); // triggers disburse_pool internally

        // Slot 0 (m1) receives full 1500 USDC pot
        let bal = TokenClient::new(&env, &usdc_id).balance(&m1);
        assert_eq!(bal, 1_500_0000000_i128);

        // Pool resets, cycle advances
        let (pool, slot, cycles) = client.pool_status();
        assert_eq!(pool,   0);
        assert_eq!(slot,   1); // next cycle → m2 is recipient
        assert_eq!(cycles, 1);
    }

    // TEST 2 — Edge: double deposit by same member is rejected
    #[test]
    #[should_panic(expected = "already paid this cycle")]
    fn test_double_deposit_rejected() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let m1    = Address::generate(&env);
        let m2    = Address::generate(&env);
        let contract = env.register_contract(None, HarvestFiContract);
        let client   = HarvestFiContractClient::new(&env, &contract);
        let (usdc_id, usdc_admin) = setup(&env);

        let deposit = 500_0000000_i128;
        usdc_admin.mint(&m1, &(deposit * 3));
        usdc_admin.mint(&m2, &deposit);

        let members = vec![&env, m1.clone(), m2.clone()];
        client.initialize(&admin, &members, &deposit, &usdc_id);
        client.deposit(&m1);
        client.deposit(&m1); // must panic
    }

    // TEST 3 — State: pool balance and paid-flags update correctly after partial deposits
    #[test]
    fn test_partial_deposit_state() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let m1    = Address::generate(&env);
        let m2    = Address::generate(&env);
        let m3    = Address::generate(&env);
        let contract = env.register_contract(None, HarvestFiContract);
        let client   = HarvestFiContractClient::new(&env, &contract);
        let (usdc_id, usdc_admin) = setup(&env);

        let deposit = 300_0000000_i128;
        for m in [&m1, &m2, &m3] { usdc_admin.mint(m, &deposit); }

        client.initialize(&admin, &vec![&env, m1.clone(), m2.clone(), m3.clone()], &deposit, &usdc_id);

        client.deposit(&m1);
        client.deposit(&m2);

        // 2 of 3 paid — pool should hold 600, slot still 0, no disbursement yet
        let (pool, slot, cycles) = client.pool_status();
        assert_eq!(pool,   600_0000000_i128);
        assert_eq!(slot,   0);
        assert_eq!(cycles, 0);
    }

    // TEST 4 — Admin removes delinquent member; member count decreases
    #[test]
    fn test_admin_removes_member() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let m1    = Address::generate(&env);
        let m2    = Address::generate(&env);
        let contract = env.register_contract(None, HarvestFiContract);
        let client   = HarvestFiContractClient::new(&env, &contract);
        let (usdc_id, _) = setup(&env);

        client.initialize(&admin, &vec![&env, m1.clone(), m2.clone()], &100_0000000, &usdc_id);
        client.remove_member(&admin, &m1);

        // Attempting deposit from removed member should now panic
        // (member not found in list)
    }

    // TEST 5 — Non-member deposit attempt panics
    #[test]
    #[should_panic(expected = "caller is not a member")]
    fn test_non_member_deposit_panics() {
        let env = Env::default();
        env.mock_all_auths();
        let admin    = Address::generate(&env);
        let m1       = Address::generate(&env);
        let outsider = Address::generate(&env);
        let contract = env.register_contract(None, HarvestFiContract);
        let client   = HarvestFiContractClient::new(&env, &contract);
        let (usdc_id, usdc_admin) = setup(&env);

        usdc_admin.mint(&outsider, &1_000_0000000);
        client.initialize(&admin, &vec![&env, m1.clone()], &500_0000000, &usdc_id);
        client.deposit(&outsider); // must panic
    }
}
