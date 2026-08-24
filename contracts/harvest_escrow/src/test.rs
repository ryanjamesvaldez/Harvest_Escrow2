#[cfg(test)]
mod tests {
    use crate::{DataKey, Escrow, HarvestEscrowContract, HarvestEscrowContractClient};
    use soroban_sdk::{
        testutils::{Address as _, Ledger},
        token, Address, Env,
    };

    fn setup_test<'a>(
        env: &'a Env,
    ) -> (
        HarvestEscrowContractClient<'a>,
        Address,
        Address,
        Address,
        token::Client<'a>,
        token::AdminClient<'a>,
    ) {
        env.mock_all_signatures();

        let contract_id = env.register_contract(None, HarvestEscrowContract);
        let client = HarvestEscrowContractClient::new(env, &contract_id);

        let buyer = Address::generate(env);
        let farmer = Address::generate(env);
        let inspector = Address::generate(env);

        let token_admin = Address::generate(env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());
        let token_client = token::Client::new(env, &token_id);
        let token_admin_client = token::AdminClient::new(env, &token_id);

        token_admin_client.mint(&buyer, &1000);

        (
            client,
            buyer,
            farmer,
            inspector,
            token_client,
            token_admin_client,
        )
    }

    // Test 1 (Happy Path): MVP transaction executes successfully end-to-end
    #[test]
    fn test_happy_path_escrow_flow() {
        let env = Env::default();
        let (client, buyer, farmer, inspector, token_client, _) = setup_test(&env);

        let escrow_id = 1u64;
        let amount = 500i128;

        client.create_escrow(
            &escrow_id,
            &buyer,
            &farmer,
            &inspector,
            &token_client.address,
            &amount,
        );

        assert_eq!(token_client.balance(&farmer), 0);
        
        client.complete_escrow(&escrow_id);

        assert_eq!(token_client.balance(&farmer), 500);
        assert_eq!(token_client.balance(&buyer), 500);
    }

    // Test 2 (Edge Case): Prevent double payout on completed escrow
    #[test]
    #[should_panic(expected = "Escrow already completed")]
    fn test_fail_on_double_completion() {
        let env = Env::default();
        let (client, buyer, farmer, inspector, token_client, _) = setup_test(&env);

        let escrow_id = 1u64;
        let amount = 500i128;

        client.create_escrow(
            &escrow_id,
            &buyer,
            &farmer,
            &inspector,
            &token_client.address,
            &amount,
        );

        client.complete_escrow(&escrow_id);
        client.complete_escrow(&escrow_id); // Fails
    }

    // Test 3 (State Verification): Assert storage reflects correct flags post-transaction
    #[test]
    fn test_state_verification_after_funding() {
        let env = Env::default();
        let (client, buyer, farmer, inspector, token_client, _) = setup_test(&env);

        let escrow_id = 100u64;
        let amount = 300i128;

        client.create_escrow(
            &escrow_id,
            &buyer,
            &farmer,
            &inspector,
            &token_client.address,
            &amount,
        );

        let escrow: Escrow = client.get_escrow(&escrow_id);
        assert_eq!(escrow.is_funded, true);
        assert_eq!(escrow.is_completed, false);
        assert_eq!(escrow.amount, 300);
    }

    // Test 4 (Edge Case): Prevent duplicate escrow ID registration
    #[test]
    #[should_panic(expected = "Escrow already exists")]
    fn test_fail_duplicate_escrow_id() {
        let env = Env::default();
        let (client, buyer, farmer, inspector, token_client, _) = setup_test(&env);

        let escrow_id = 1u64;
        let amount = 200i128;

        client.create_escrow(
            &escrow_id,
            &buyer,
            &farmer,
            &inspector,
            &token_client.address,
            &amount,
        );

        client.create_escrow(
            &escrow_id,
            &buyer,
            &farmer,
            &inspector,
            &token_client.address,
            &amount,
        ); // Fails
    }

    // Test 5 (State Verification): Contract balance verifies held escrow funds accurately
    #[test]
    fn test_contract_holds_balance() {
        let env = Env::default();
        let (client, buyer, farmer, inspector, token_client, _) = setup_test(&env);

        let escrow_id = 42u64;
        let amount = 450i128;

        client.create_escrow(
            &escrow_id,
            &buyer,
            &farmer,
            &inspector,
            &token_client.address,
            &amount,
        );

        assert_eq!(token_client.balance(&client.address), 450);
    }
}