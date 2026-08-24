
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Escrow(u64), // Key to store Escrow details by ID
}

#[contracttype]
#[derive(Clone, PartialEq, Debug)]
pub struct Escrow {
    pub buyer: Address,
    pub farmer: Address,
    pub inspector: Address,
    pub token: Address,
    pub amount: i128,
    pub is_funded: bool,
    pub is_completed: bool,
}

#[contract]
pub struct HarvestEscrowContract;

#[contractimpl]
impl HarvestEscrowContract {
    /// Initializes and funds an escrow agreement for agricultural trade
    pub fn create_escrow(
        env: Env,
        escrow_id: u64,
        buyer: Address,
        farmer: Address,
        inspector: Address,
        token: Address,
        amount: i128,
    ) {
        buyer.require_auth();

        // Ensure escrow ID does not already exist
        let key = DataKey::Escrow(escrow_id);
        if env.storage().persistent().has(&key) {
            panic!("Escrow already exists");
        }

        // Transfer tokens from buyer to contract address
        let client = token::Client::new(&env, &token);
        client.transfer(&buyer, &env.current_contract_address(), &amount);

        let escrow = Escrow {
            buyer,
            farmer,
            inspector,
            token,
            amount,
            is_funded: true,
            is_completed: false,
        };

        env.storage().persistent().set(&key, &escrow);
    }

    /// Inspector approves delivery and triggers automatic release of funds to the farmer
    pub fn complete_escrow(env: Env, escrow_id: u64) {
        let key = DataKey::Escrow(escrow_id);
        let mut escrow: Escrow = env
            .storage()
            .persistent()
            .get(&key)
            .expect("Escrow not found");

        // Ensure contract state validity
        if escrow.is_completed {
            panic!("Escrow already completed");
        }

        // Only designated inspector can authorize release
        escrow.inspector.require_auth();

        // Transfer escrowed funds from contract to farmer
        let client = token::Client::new(&env, &escrow.token);
        client.transfer(&env.current_contract_address(), &escrow.farmer, &escrow.amount);

        escrow.is_completed = true;
        env.storage().persistent().set(&key, &escrow);
    }

    /// Fetch escrow record state
    pub fn get_escrow(env: Env, escrow_id: u64) -> Escrow {
        let key = DataKey::Escrow(escrow_id);
        env.storage()
            .persistent()
            .get(&key)
            .expect("Escrow not found")
    }
}