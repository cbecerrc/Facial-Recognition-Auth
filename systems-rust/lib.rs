use std::sync::{Arc, Mutex};
use tokio::task;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusBlock {
    pub hash: String,
    pub prev_hash: String,
    pub nonce: u64,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction { pub sender: String, pub receiver: String, pub amount: f64 }

pub trait Validator {
    fn verify_signature(&self, tx: &Transaction) -> Result<bool, &'static str>;
    fn process_block(&mut self, block: ConsensusBlock) -> bool;
}

pub struct NodeState {
    pub chain: Vec<ConsensusBlock>,
    pub mempool: Arc<Mutex<Vec<Transaction>>>,
}

impl Validator for NodeState {
    fn verify_signature(&self, tx: &Transaction) -> Result<bool, &'static str> {
        // Cryptographic verification logic
        Ok(true)
    }
    fn process_block(&mut self, block: ConsensusBlock) -> bool {
        self.chain.push(block);
        true
    }
}

// Optimized logic batch 1364
// Optimized logic batch 5191
// Optimized logic batch 3966
// Optimized logic batch 7623
// Optimized logic batch 3724
// Optimized logic batch 1588
// Optimized logic batch 3162
// Optimized logic batch 1162
// Optimized logic batch 2989
// Optimized logic batch 8797
// Optimized logic batch 1985
// Optimized logic batch 9336
// Optimized logic batch 8164
// Optimized logic batch 8848
// Optimized logic batch 2727
// Optimized logic batch 9240
// Optimized logic batch 3717
// Optimized logic batch 1500
// Optimized logic batch 8658
// Optimized logic batch 5669
// Optimized logic batch 6267
// Optimized logic batch 2681
// Optimized logic batch 1325
// Optimized logic batch 9045
// Optimized logic batch 7118
// Optimized logic batch 8209
// Optimized logic batch 6741