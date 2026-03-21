//! Copy-on-write (CoW) transaction system for BTRFS
//!
//! This module implements the copy-on-write semantics that are fundamental
//! to BTRFS. All modifications are performed in transactions, and blocks
//! are never overwritten in place.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use super::block_device::Result as BlockResult;
use super::cache::BlockCache;
use super::structures::BTRFS_BLOCK_SIZE;

/// Transaction state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionState {
    /// Transaction is active (modifications in progress)
    Active,
    /// Transaction is committing (writing to disk)
    Committing,
    /// Transaction is committed (on disk)
    Committed,
    /// Transaction was aborted
    Aborted,
}

/// CoW transaction
pub struct CowTransaction {
    /// Transaction ID
    pub id: u64,
    /// Transaction state
    pub state: TransactionState,
    /// Original blocks that have been copied
    pub original_blocks: BTreeMap<u64, Vec<u8>>,
    /// New blocks allocated for this transaction
    pub new_blocks: BTreeSet<u64>,
    /// Blocks that need to be freed after commit
    pub blocks_to_free: BTreeSet<u64>,
}

impl CowTransaction {
    /// Create a new transaction
    pub fn new(id: u64) -> Self {
        Self {
            id,
            state: TransactionState::Active,
            original_blocks: BTreeMap::new(),
            new_blocks: BTreeSet::new(),
            blocks_to_free: BTreeSet::new(),
        }
    }

    /// Copy a block for modification (CoW)
    pub fn copy_block(&mut self, block_num: u64, original_data: &[u8]) -> u64 {
        // Save original block if not already saved
        if !self.original_blocks.contains_key(&block_num) {
            self.original_blocks
                .insert(block_num, original_data.to_vec());
        }

        // Allocate new block (in reality, this would come from extent tree)
        let new_block_num = block_num + 1000000 + self.id; // Simple allocation for now

        self.new_blocks.insert(new_block_num);
        new_block_num
    }

    /// Mark a block to be freed after transaction commit
    pub fn mark_block_to_free(&mut self, block_num: u64) {
        self.blocks_to_free.insert(block_num);
    }

    /// Commit the transaction
    pub fn commit(&mut self, cache: &BlockCache) -> BlockResult<()> {
        self.state = TransactionState::Committing;

        // Write all new blocks to cache
        for &block_num in &self.new_blocks {
            // In a real implementation, we would write actual data
            // For now, just mark as written
            let dummy_data = vec![0u8; BTRFS_BLOCK_SIZE];
            cache.write_block(block_num, &dummy_data, true)?;
        }

        self.state = TransactionState::Committed;
        Ok(())
    }

    /// Abort the transaction
    pub fn abort(&mut self) {
        self.state = TransactionState::Aborted;

        // Clear all transaction data
        self.original_blocks.clear();
        self.new_blocks.clear();
        self.blocks_to_free.clear();
    }

    /// Check if transaction is active
    pub fn is_active(&self) -> bool {
        self.state == TransactionState::Active
    }

    /// Check if transaction is committed
    pub fn is_committed(&self) -> bool {
        self.state == TransactionState::Committed
    }
}

/// CoW transaction manager
pub struct CowManager {
    /// Current transaction ID
    current_transaction_id: u64,
    /// Active transaction (if any)
    active_transaction: Option<CowTransaction>,
    /// Committed transactions (for reference counting)
    committed_transactions: Vec<u64>,
    /// Block cache reference
    cache: Option<alloc::sync::Arc<spin::Mutex<BlockCache>>>,
}

impl CowManager {
    /// Create a new CoW manager
    pub fn new() -> Self {
        Self {
            current_transaction_id: 1,
            active_transaction: None,
            committed_transactions: Vec::new(),
            cache: None,
        }
    }

    /// Set block cache (must be called before using transactions)
    pub fn set_cache(&mut self, cache: alloc::sync::Arc<spin::Mutex<BlockCache>>) {
        self.cache = Some(cache);
    }

    /// Start a new transaction
    pub fn start_transaction(&mut self) -> Result<u64, String> {
        if self.active_transaction.is_some() {
            return Err("Transaction already active".to_string());
        }

        let transaction = CowTransaction::new(self.current_transaction_id);
        self.active_transaction = Some(transaction);
        let id = self.current_transaction_id;
        self.current_transaction_id += 1;

        Ok(id)
    }

    /// Commit the current transaction
    pub fn commit_transaction(&mut self) -> Result<(), String> {
        let cache = self.cache.as_ref().ok_or("Cache not set")?;
        let cache_lock = cache.lock();

        if let Some(ref mut transaction) = self.active_transaction {
            transaction
                .commit(&cache_lock)
                .map_err(|e| format!("Failed to commit transaction: {:?}", e))?;
            self.committed_transactions.push(transaction.id);
            self.active_transaction = None;
            Ok(())
        } else {
            Err("No active transaction".to_string())
        }
    }

    /// Abort the current transaction
    pub fn abort_transaction(&mut self) {
        if let Some(ref mut transaction) = self.active_transaction {
            transaction.abort();
            self.active_transaction = None;
        }
    }

    /// Copy a block for modification (CoW)
    pub fn copy_block(&mut self, block_num: u64, original_data: &[u8]) -> Result<u64, String> {
        if let Some(ref mut transaction) = self.active_transaction {
            Ok(transaction.copy_block(block_num, original_data))
        } else {
            Err("No active transaction".to_string())
        }
    }

    /// Mark a block to be freed
    pub fn mark_block_to_free(&mut self, block_num: u64) -> Result<(), String> {
        if let Some(ref mut transaction) = self.active_transaction {
            transaction.mark_block_to_free(block_num);
            Ok(())
        } else {
            Err("No active transaction".to_string())
        }
    }

    /// Check if there's an active transaction
    pub fn has_active_transaction(&self) -> bool {
        self.active_transaction.is_some()
    }

    /// Get current transaction ID
    pub fn current_transaction_id(&self) -> Option<u64> {
        self.active_transaction.as_ref().map(|t| t.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::sync::Arc;
    use spin::Mutex;

    #[test]
    fn test_transaction_creation() {
        let transaction = CowTransaction::new(1);
        assert_eq!(transaction.id, 1);
        assert!(transaction.is_active());
        assert!(!transaction.is_committed());
        assert!(transaction.original_blocks.is_empty());
        assert!(transaction.new_blocks.is_empty());
    }

    #[test]
    fn test_copy_block() {
        let mut transaction = CowTransaction::new(1);
        let original_data = vec![1u8; BTRFS_BLOCK_SIZE];

        let new_block = transaction.copy_block(100, &original_data);
        assert!(new_block > 100);
        assert!(transaction.original_blocks.contains_key(&100));
        assert!(transaction.new_blocks.contains(&new_block));
    }

    #[test]
    fn test_cow_manager_basics() {
        let mut manager = CowManager::new();

        // Can't commit without active transaction
        assert!(manager.commit_transaction().is_err());

        // Start transaction
        let id = manager.start_transaction().unwrap();
        assert_eq!(id, 1);
        assert!(manager.has_active_transaction());

        // Can't start another transaction
        assert!(manager.start_transaction().is_err());

        // Abort transaction
        manager.abort_transaction();
        assert!(!manager.has_active_transaction());
    }

    #[test]
    fn test_transaction_lifecycle() {
        let mut manager = CowManager::new();

        // Create dummy cache
        let ramdisk = super::super::block_device::RamDisk::new(65536);
        let cache = BlockCache::new(Arc::new(ramdisk), 16);
        manager.set_cache(Arc::new(Mutex::new(cache)));

        // Start and commit transaction
        manager.start_transaction().unwrap();
        assert!(manager.commit_transaction().is_ok());
        assert!(!manager.has_active_transaction());
        assert_eq!(manager.committed_transactions.len(), 1);
    }
}
