#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Structure to track creator's tip statistics
#[contracttype]
#[derive(Clone)]
pub struct CreatorStats {
    pub total_tips: i128,        // Total amount of tips received
    pub tip_count: u64,          // Number of tips received
    pub creator_address: Address // Creator's wallet address
}

// For storing creator statistics
const CREATOR_STATS: Symbol = symbol_short!("CR_STATS");

// Mapping tip ID to tip details
#[contracttype]
pub enum TipBook {
    Tip(u64)
}

// Structure for individual tip records
#[contracttype]
#[derive(Clone)]
pub struct TipRecord {
    pub tip_id: u64,
    pub tipper: Address,
    pub amount: i128,
    pub timestamp: u64,
    pub message: Symbol
}

// Counter for generating unique tip IDs
const TIP_COUNTER: Symbol = symbol_short!("TIP_CNT");

#[contract]
pub struct TipJarContract;

#[contractimpl]
impl TipJarContract {
    
    // Initialize the tip jar for a content creator
    pub fn initialize(env: Env, creator: Address) {
        creator.require_auth();
        
        let stats = CreatorStats {
            total_tips: 0,
            tip_count: 0,
            creator_address: creator.clone()
        };
        
        env.storage().instance().set(&CREATOR_STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Tip Jar initialized for creator: {:?}", creator);
    }
    
    // Send a tip to the content creator
    pub fn send_tip(env: Env, tipper: Address, amount: i128, message: Symbol) -> u64 {
        tipper.require_auth();
        
        // Validate tip amount
        if amount <= 0 {
            log!(&env, "Tip amount must be greater than 0");
            panic!("Invalid tip amount");
        }
        
        // Get current tip counter
        let mut tip_count: u64 = env.storage().instance().get(&TIP_COUNTER).unwrap_or(0);
        tip_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create tip record
        let tip_record = TipRecord {
            tip_id: tip_count,
            tipper: tipper.clone(),
            amount: amount.clone(),
            timestamp,
            message
        };
        
        // Update creator statistics
        let mut stats = Self::get_creator_stats(env.clone());
        stats.total_tips += amount;
        stats.tip_count += 1;
        
        // Store tip record and updated stats
        env.storage().instance().set(&TipBook::Tip(tip_count), &tip_record);
        env.storage().instance().set(&CREATOR_STATS, &stats);
        env.storage().instance().set(&TIP_COUNTER, &tip_count);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Tip sent! Tip ID: {}, Amount: {}", tip_count, amount);
        
        tip_count
    }
    
    // Get creator statistics
    pub fn get_creator_stats(env: Env) -> CreatorStats {
        env.storage().instance().get(&CREATOR_STATS).unwrap_or(CreatorStats {
            total_tips: 0,
            tip_count: 0,
            creator_address: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"))
        })
    }
    
    // View a specific tip by ID
    pub fn view_tip(env: Env, tip_id: u64) -> TipRecord {
        let key = TipBook::Tip(tip_id);
        
        env.storage().instance().get(&key).unwrap_or(TipRecord {
            tip_id: 0,
            tipper: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            timestamp: 0,
            message: symbol_short!("NOT_FOUND")
        })
    }
}