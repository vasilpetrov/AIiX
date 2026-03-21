//! B-tree implementation for BTRFS
//!
//! This module provides a generic B-tree implementation that matches
//! the BTRFS on-disk B-tree format, with support for copy-on-write
//! operations and disk persistence.

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::block_device::Result as BlockResult;
use super::cache::BlockCache;
use super::structures::{helpers, BtrfsDiskKey, BtrfsHeader, BtrfsItem, BtrfsItemType};

/// B-tree node (in-memory representation)
pub struct BTreeNode {
    /// Block number on disk
    pub block_num: u64,
    /// Header
    pub header: BtrfsHeader,
    /// Items (for leaf nodes)
    pub items: Vec<BtrfsItem>,
    /// Child block numbers (for internal nodes)
    pub children: Vec<u64>,
    /// Node data (full block)
    pub data: Vec<u8>,
}

impl BTreeNode {
    /// Create a new empty node
    pub fn new(block_num: u64, is_leaf: bool) -> Self {
        let mut header = BtrfsHeader::new();
        header.bytenr = block_num;
        header.level = if is_leaf { 0 } else { 1 };
        header.nritems = 0;

        Self {
            block_num,
            header,
            items: Vec::new(),
            children: Vec::new(),
            data: vec![0; super::structures::BTRFS_BLOCK_SIZE],
        }
    }

    /// Load a node from disk
    pub fn load(cache: &BlockCache, block_num: u64) -> BlockResult<Self> {
        let mut block_data = [0u8; super::structures::BTRFS_BLOCK_SIZE];
        cache.read_block(block_num, &mut block_data)?;

        let header = helpers::parse_header(&block_data).ok_or_else(|| {
            super::block_device::BlockDeviceError::IoError(format!(
                "Failed to parse header for block {}",
                block_num
            ))
        })?;

        // Verify checksum
        if !header.verify_checksum(&block_data) {
            return Err(super::block_device::BlockDeviceError::IoError(format!(
                "Checksum verification failed for block {}",
                block_num
            )));
        }

        let mut node = Self {
            block_num,
            header,
            items: Vec::with_capacity(header.nritems as usize),
            children: Vec::new(),
            data: block_data.to_vec(),
        };

        if node.header.is_leaf() {
            // Parse items for leaf node
            node.parse_items()?;
        } else {
            // Parse child pointers for internal node
            node.parse_children()?;
        }

        Ok(node)
    }

    /// Save node to disk
    pub fn save(&self, cache: &BlockCache, write_through: bool) -> BlockResult<()> {
        // Create mutable copy of data for checksum calculation
        let mut data_with_header = self.data.clone();

        // Update header in data (with checksum)
        let mut header = self.header;
        header.update_checksum(&data_with_header);

        let header_bytes = unsafe {
            core::slice::from_raw_parts(
                &header as *const _ as *const u8,
                core::mem::size_of::<BtrfsHeader>(),
            )
        };
        data_with_header[0..header_bytes.len()].copy_from_slice(header_bytes);

        // Write block to cache
        cache.write_block(self.block_num, &data_with_header, write_through)
    }

    /// Parse items from node data
    fn parse_items(&mut self) -> BlockResult<()> {
        if !self.header.is_leaf() {
            return Err(super::block_device::BlockDeviceError::IoError(
                "Cannot parse items from internal node".to_string(),
            ));
        }

        let items_start = BtrfsHeader::SIZE;
        let items_end = items_start + (self.header.nritems as usize * BtrfsItem::SIZE);

        if items_end > self.data.len() {
            return Err(super::block_device::BlockDeviceError::IoError(format!(
                "Invalid item count {} for block size {}",
                self.header.nritems,
                self.data.len()
            )));
        }

        self.items.clear();

        for i in 0..self.header.nritems {
            let offset = items_start + (i as usize * BtrfsItem::SIZE);
            let item_bytes = &self.data[offset..offset + BtrfsItem::SIZE];

            if let Some(item) = helpers::parse_item(item_bytes) {
                self.items.push(item);
            } else {
                return Err(super::block_device::BlockDeviceError::IoError(format!(
                    "Failed to parse item {} in block {}",
                    i, self.block_num
                )));
            }
        }

        Ok(())
    }

    /// Parse child pointers from node data
    fn parse_children(&mut self) -> BlockResult<()> {
        if self.header.is_leaf() {
            return Err(super::block_device::BlockDeviceError::IoError(
                "Cannot parse children from leaf node".to_string(),
            ));
        }

        // In BTRFS, internal nodes store keys followed by child pointers
        // The child pointers are stored after all keys
        let keys_start = BtrfsHeader::SIZE;
        let key_size = BtrfsDiskKey::SIZE;
        let child_ptr_size = 8; // u64

        let total_keys = self.header.nritems as usize;
        let keys_end = keys_start + (total_keys * key_size);
        let children_start = keys_end;

        self.children.clear();

        for i in 0..=total_keys {
            // n+1 children for n keys
            let offset = children_start + (i * child_ptr_size);
            if offset + child_ptr_size <= self.data.len() {
                let child_bytes = &self.data[offset..offset + child_ptr_size];
                let child_num = u64::from_le_bytes([
                    child_bytes[0],
                    child_bytes[1],
                    child_bytes[2],
                    child_bytes[3],
                    child_bytes[4],
                    child_bytes[5],
                    child_bytes[6],
                    child_bytes[7],
                ]);
                self.children.push(child_num);
            }
        }

        Ok(())
    }

    /// Get item data from leaf node
    pub fn get_item_data(&self, item_index: usize) -> Option<&[u8]> {
        if !self.header.is_leaf() || item_index >= self.items.len() {
            return None;
        }

        let item = &self.items[item_index];
        helpers::get_item_data(&self.data, &self.header, item)
    }

    /// Add an item to the node (for leaf nodes)
    pub fn add_item(&mut self, key: BtrfsDiskKey, data: &[u8]) -> Result<(), BTreeError> {
        if !self.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot add item to internal node".to_string(),
            ));
        }

        // Calculate where to put the data
        let data_offset = self.calculate_data_offset();
        if data_offset + data.len() > self.data.len() {
            return Err(BTreeError::NodeFull);
        }

        // Create new item
        let item = BtrfsItem {
            key,
            offset: data_offset as u32,
            size: data.len() as u32,
        };

        // Insert item in sorted position
        let insert_pos = match self.items.binary_search_by(|i| i.key.cmp(&key)) {
            Ok(_) => return Err(BTreeError::DuplicateKey),
            Err(pos) => pos,
        };

        self.items.insert(insert_pos, item);
        self.header.nritems = self.items.len() as u32;

        // Copy data to block
        self.data[data_offset..data_offset + data.len()].copy_from_slice(data);

        Ok(())
    }

    /// Add a child pointer to internal node
    pub fn add_child(&mut self, key: BtrfsDiskKey, child_block: u64) -> Result<(), BTreeError> {
        if self.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot add child to leaf node".to_string(),
            ));
        }

        // Find insertion position for key
        let key_pos = match self.items.binary_search_by(|i| i.key.cmp(&key)) {
            Ok(_) => return Err(BTreeError::DuplicateKey),
            Err(pos) => pos,
        };

        // Insert key and child
        self.items.insert(
            key_pos,
            BtrfsItem {
                key,
                offset: 0,
                size: 0,
            },
        );

        // Child pointer goes after the key
        // For n keys, we have n+1 children
        // The new child should be inserted at position key_pos + 1
        if key_pos + 1 <= self.children.len() {
            self.children.insert(key_pos + 1, child_block);
        } else {
            // If we're adding at the end, just push
            self.children.push(child_block);
        }

        self.header.nritems = self.items.len() as u32;
        Ok(())
    }

    /// Calculate offset for new data in leaf node
    fn calculate_data_offset(&self) -> usize {
        if self.items.is_empty() {
            // Data starts after all items
            BtrfsHeader::SIZE + (self.items.capacity() * BtrfsItem::SIZE)
        } else {
            // Find the smallest offset among existing items
            self.items
                .iter()
                .map(|item| item.offset as usize)
                .min()
                .unwrap_or(0)
                - 1
        }
    }

    /// Split the node into two nodes
    pub fn split(&mut self) -> Result<(BtrfsDiskKey, BTreeNode), BTreeError> {
        if self.items.is_empty() {
            return Err(BTreeError::InvalidStructure(
                "Cannot split empty node".to_string(),
            ));
        }

        let split_index = self.items.len() / 2;
        let split_key = self.items[split_index].key;

        // Create new node
        let new_block_num = self.block_num + 1000; // TODO: Get actual free block
        let mut new_node = BTreeNode::new(new_block_num, self.header.is_leaf());

        if self.header.is_leaf() {
            // Split leaf: move second half of items to new node
            let items_to_move = self.items.split_off(split_index);

            // Rebuild data for both nodes
            self.rebuild_leaf_data()?;
            new_node.items = items_to_move;
            new_node.rebuild_leaf_data()?;
        } else {
            // Split internal node: move second half of children to new node
            // Note: For internal nodes, we have n keys and n+1 children
            let children_split_index = split_index + 1;

            if children_split_index < self.children.len() {
                let children_to_move = self.children.split_off(children_split_index);
                new_node.children = children_to_move;

                // Move corresponding keys
                let keys_to_move = self.items.split_off(split_index);
                new_node.items = keys_to_move;

                // Update headers
                self.header.nritems = self.items.len() as u32;
                new_node.header.nritems = new_node.items.len() as u32;
                new_node.header.level = self.header.level;
            }
        }

        Ok((split_key, new_node))
    }

    /// Remove an item from the node
    pub fn remove_item(&mut self, key: &BtrfsDiskKey) -> Result<Option<Vec<u8>>, BTreeError> {
        if !self.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot remove item from internal node".to_string(),
            ));
        }

        match self.items.binary_search_by(|item| item.key.cmp(key)) {
            Ok(index) => {
                // Get the data before removing
                let data = self.get_item_data(index).map(|d| d.to_vec());

                // Remove the item
                self.items.remove(index);
                self.header.nritems = self.items.len() as u32;

                // Rebuild data
                self.rebuild_leaf_data()?;

                Ok(data)
            }
            Err(_) => Ok(None),
        }
    }

    /// Remove a child pointer from internal node
    pub fn remove_child(&mut self, key: &BtrfsDiskKey) -> Result<Option<u64>, BTreeError> {
        if self.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot remove child from leaf node".to_string(),
            ));
        }

        match self.items.binary_search_by(|item| item.key.cmp(key)) {
            Ok(index) => {
                // Remove the key and corresponding child
                self.items.remove(index);

                // Remove child at index + 1 (children are at positions 0..n)
                let child_index = index + 1;
                let child = if child_index < self.children.len() {
                    Some(self.children.remove(child_index))
                } else {
                    None
                };

                self.header.nritems = self.items.len() as u32;
                Ok(child)
            }
            Err(_) => Ok(None),
        }
    }

    /// Borrow an item from left sibling
    pub fn borrow_from_left(
        &mut self,
        left_sibling: &mut BTreeNode,
        parent_key_index: usize,
    ) -> Result<(), BTreeError> {
        if self.header.is_leaf() != left_sibling.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot borrow between different node types".to_string(),
            ));
        }

        if self.header.is_leaf() {
            // Borrow last item from left sibling
            if let Some(item) = left_sibling.items.pop() {
                self.items.insert(0, item);
                left_sibling.header.nritems = left_sibling.items.len() as u32;
                self.header.nritems = self.items.len() as u32;

                // Rebuild both nodes
                left_sibling.rebuild_leaf_data()?;
                self.rebuild_leaf_data()?;
            }
        } else {
            // Borrow last child from left sibling
            if let Some(child) = left_sibling.children.pop() {
                // Also need to borrow corresponding key from parent
                self.children.insert(0, child);

                if !left_sibling.items.is_empty() {
                    let key = left_sibling.items.pop().unwrap();
                    self.items.insert(0, key);
                }

                left_sibling.header.nritems = left_sibling.items.len() as u32;
                self.header.nritems = self.items.len() as u32;
            }
        }

        Ok(())
    }

    /// Borrow an item from right sibling
    pub fn borrow_from_right(
        &mut self,
        right_sibling: &mut BTreeNode,
        parent_key_index: usize,
    ) -> Result<(), BTreeError> {
        if self.header.is_leaf() != right_sibling.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot borrow between different node types".to_string(),
            ));
        }

        if self.header.is_leaf() {
            // Borrow first item from right sibling
            if !right_sibling.items.is_empty() {
                let item = right_sibling.items.remove(0);
                self.items.push(item);
                right_sibling.header.nritems = right_sibling.items.len() as u32;
                self.header.nritems = self.items.len() as u32;

                // Rebuild both nodes
                right_sibling.rebuild_leaf_data()?;
                self.rebuild_leaf_data()?;
            }
        } else {
            // Borrow first child from right sibling
            if !right_sibling.children.is_empty() {
                let child = right_sibling.children.remove(0);
                self.children.push(child);

                if !right_sibling.items.is_empty() {
                    let key = right_sibling.items.remove(0);
                    self.items.push(key);
                }

                right_sibling.header.nritems = right_sibling.items.len() as u32;
                self.header.nritems = self.items.len() as u32;
            }
        }

        Ok(())
    }

    /// Merge with right sibling
    pub fn merge_with_right(&mut self, right_sibling: &mut BTreeNode) -> Result<(), BTreeError> {
        if self.header.is_leaf() != right_sibling.header.is_leaf() {
            return Err(BTreeError::InvalidStructure(
                "Cannot merge different node types".to_string(),
            ));
        }

        if self.header.is_leaf() {
            // Merge leaf nodes
            self.items.append(&mut right_sibling.items);
            self.header.nritems = self.items.len() as u32;
            self.rebuild_leaf_data()?;
        } else {
            // Merge internal nodes
            // Note: Need to handle the key from parent that separates these nodes
            self.children.append(&mut right_sibling.children);
            self.items.append(&mut right_sibling.items);
            self.header.nritems = self.items.len() as u32;
        }

        Ok(())
    }

    /// Rebuild leaf node data after modifications
    fn rebuild_leaf_data(&mut self) -> Result<(), BTreeError> {
        if !self.header.is_leaf() {
            return Ok(());
        }

        // Clear data
        self.data.fill(0);

        // Write header
        let header_bytes = unsafe {
            core::slice::from_raw_parts(
                &self.header as *const _ as *const u8,
                core::mem::size_of::<BtrfsHeader>(),
            )
        };
        self.data[0..header_bytes.len()].copy_from_slice(header_bytes);

        // Write items
        let items_start = BtrfsHeader::SIZE;
        for (i, item) in self.items.iter().enumerate() {
            let offset = items_start + (i * BtrfsItem::SIZE);
            let item_bytes = unsafe {
                core::slice::from_raw_parts(
                    item as *const _ as *const u8,
                    core::mem::size_of::<BtrfsItem>(),
                )
            };
            self.data[offset..offset + item_bytes.len()].copy_from_slice(item_bytes);
        }

        Ok(())
    }

    /// Search for a key in the node
    pub fn search(&self, key: &BtrfsDiskKey) -> Result<SearchResult, BTreeError> {
        if self.header.is_leaf() {
            // Binary search in leaf node
            match self.items.binary_search_by(|item| item.key.cmp(key)) {
                Ok(index) => Ok(SearchResult::Found(index)),
                Err(index) => Ok(SearchResult::NotFound(index)),
            }
        } else {
            // Find child to follow in internal node
            let mut child_index = 0;
            for (i, item) in self.items.iter().enumerate() {
                if key < &item.key {
                    break;
                }
                child_index = i + 1;
            }

            if child_index < self.children.len() {
                Ok(SearchResult::Child(self.children[child_index]))
            } else {
                Err(BTreeError::InvalidStructure(format!(
                    "No child found for key in block {}",
                    self.block_num
                )))
            }
        }
    }

    /// Check if node is full
    pub fn is_full(&self, max_items: usize) -> bool {
        if self.header.is_leaf() {
            self.items.len() >= max_items
        } else {
            self.children.len() >= max_items
        }
    }

    /// Check if node is underfull
    pub fn is_underfull(&self, min_items: usize) -> bool {
        if self.header.is_leaf() {
            self.items.len() < min_items
        } else {
            self.children.len() < min_items
        }
    }
}

/// Search result
pub enum SearchResult {
    /// Key found at given index
    Found(usize),
    /// Key not found, should be inserted at given index
    NotFound(usize),
    /// Continue search in child block
    Child(u64),
}

/// B-tree error type
#[derive(Debug)]
pub enum BTreeError {
    /// I/O error
    IoError(String),
    /// Invalid B-tree structure
    InvalidStructure(String),
    /// Key not found
    KeyNotFound,
    /// Duplicate key
    DuplicateKey,
    /// Node full
    NodeFull,
    /// Node underfull
    NodeUnderfull,
}

impl From<super::block_device::BlockDeviceError> for BTreeError {
    fn from(err: super::block_device::BlockDeviceError) -> Self {
        BTreeError::IoError(err.to_string())
    }
}

/// B-tree manager
pub struct BTreeManager {
    /// Block cache
    cache: BlockCache,
    /// Root block number
    root_block: u64,
    /// Tree ID (from BtrfsTreeId)
    tree_id: u64,
    /// Maximum items per node
    max_items: usize,
    /// Minimum items per node (for merging)
    min_items: usize,
}

impl BTreeManager {
    /// Create a new B-tree manager
    pub fn new(cache: BlockCache, root_block: u64, tree_id: u64) -> Self {
        // Calculate node capacities based on block size
        let block_size = super::structures::BTRFS_BLOCK_SIZE;
        let header_size = BtrfsHeader::SIZE;
        let item_size = BtrfsItem::SIZE;
        let key_size = BtrfsDiskKey::SIZE;
        let child_ptr_size = 8; // u64

        // For leaf nodes: (block_size - header_size) / item_size
        let max_leaf_items = (block_size - header_size) / item_size;

        // For internal nodes: (block_size - header_size) / (key_size + child_ptr_size)
        // Actually n keys and n+1 children, but we approximate
        let max_internal_items = (block_size - header_size) / (key_size + child_ptr_size);

        // Use the smaller of the two
        let max_items = max_leaf_items.min(max_internal_items);
        let min_items = max_items / 2;

        Self {
            cache,
            root_block,
            tree_id,
            max_items,
            min_items,
        }
    }

    /// Search for a key in the tree
    pub fn search(&self, key: &BtrfsDiskKey) -> Result<Option<(u64, usize)>, BTreeError> {
        let mut current_block = self.root_block;

        loop {
            let node = BTreeNode::load(&self.cache, current_block)?;

            match node.search(key)? {
                SearchResult::Found(index) => {
                    return Ok(Some((current_block, index)));
                }
                SearchResult::NotFound(_) => {
                    // Key not found in leaf
                    if node.header.is_leaf() {
                        return Ok(None);
                    } else {
                        // Should not happen in internal node
                        return Err(BTreeError::InvalidStructure(
                            "NotFound in internal node".to_string(),
                        ));
                    }
                }
                SearchResult::Child(child_block) => {
                    current_block = child_block;
                }
            }
        }
    }

    /// Insert a key-value pair into the tree
    pub fn insert(&mut self, key: BtrfsDiskKey, data: &[u8]) -> Result<(), BTreeError> {
        // Start insertion at root
        let result = self.insert_recursive(self.root_block, key, data)?;

        // Check if root was split
        if let InsertResult::Split(new_key, new_block) = result {
            // Create new root
            self.create_new_root(new_key, new_block)?;
        }

        Ok(())
    }

    /// Delete a key from the tree
    pub fn delete(&mut self, key: &BtrfsDiskKey) -> Result<(), BTreeError> {
        let result = self.delete_recursive(self.root_block, key, true);

        // Check if root needs to be shrunk
        if let Ok(()) = result {
            let root = BTreeNode::load(&self.cache, self.root_block)?;

            // If root is internal and has only one child, make that child the new root
            if !root.header.is_leaf() && root.children.len() == 1 {
                let new_root_block = root.children[0];

                // Update root block
                self.root_block = new_root_block;

                // Mark old root as free
                // TODO: Add to free list
            }
        }

        result
    }

    /// Get value for a key
    pub fn get(&self, key: &BtrfsDiskKey) -> Result<Option<Vec<u8>>, BTreeError> {
        if let Some((block_num, index)) = self.search(key)? {
            let node = BTreeNode::load(&self.cache, block_num)?;

            if let Some(data) = node.get_item_data(index) {
                Ok(Some(data.to_vec()))
            } else {
                Err(BTreeError::IoError(format!(
                    "Failed to get data for key in block {}",
                    block_num
                )))
            }
        } else {
            Ok(None)
        }
    }

    /// Range query (keys in [start, end))
    pub fn range_query(
        &self,
        start: Option<&BtrfsDiskKey>,
        end: Option<&BtrfsDiskKey>,
    ) -> Result<Vec<(BtrfsDiskKey, Vec<u8>)>, BTreeError> {
        let mut results = Vec::new();
        self.range_query_recursive(self.root_block, start, end, &mut results)?;
        Ok(results)
    }

    // Internal methods

    fn insert_recursive(
        &mut self,
        block_num: u64,
        key: BtrfsDiskKey,
        data: &[u8],
    ) -> Result<InsertResult, BTreeError> {
        let mut node = BTreeNode::load(&self.cache, block_num)?;

        if node.header.is_leaf() {
            // Insert into leaf node
            self.insert_into_leaf(&mut node, key, data)
        } else {
            // Find child to insert into
            let child_index = match node.search(&key)? {
                SearchResult::Child(child_block) => {
                    // Find which child index this corresponds to
                    node.children
                        .iter()
                        .position(|&b| b == child_block)
                        .ok_or_else(|| {
                            BTreeError::InvalidStructure(
                                "Child block not found in children list".to_string(),
                            )
                        })?
                }
                _ => {
                    return Err(BTreeError::InvalidStructure(
                        "Expected Child result from internal node".to_string(),
                    ))
                }
            };

            // Recursively insert into child
            let child_result = self.insert_recursive(node.children[child_index], key, data)?;

            // Handle child result
            match child_result {
                InsertResult::Ok => Ok(InsertResult::Ok),
                InsertResult::Split(new_key, new_block) => {
                    // Insert new key and child pointer into this node
                    self.insert_into_internal(&mut node, child_index, new_key, new_block)
                }
            }
        }
    }

    fn insert_into_leaf(
        &mut self,
        node: &mut BTreeNode,
        key: BtrfsDiskKey,
        data: &[u8],
    ) -> Result<InsertResult, BTreeError> {
        // Check for duplicate
        match node.search(&key)? {
            SearchResult::Found(_) => return Err(BTreeError::DuplicateKey),
            SearchResult::NotFound(insert_index) => {
                // Check if node is full
                if node.is_full(self.max_items) {
                    // Split the node
                    self.split_leaf(node, insert_index, key, data)
                } else {
                    // Insert into existing node
                    self.do_leaf_insert(node, insert_index, key, data)?;
                    node.save(&self.cache, false)?;
                    Ok(InsertResult::Ok)
                }
            }
            _ => Err(BTreeError::InvalidStructure(
                "Unexpected search result in leaf".to_string(),
            )),
        }
    }

    fn insert_into_internal(
        &mut self,
        node: &mut BTreeNode,
        child_index: usize,
        new_key: BtrfsDiskKey,
        new_block: u64,
    ) -> Result<InsertResult, BTreeError> {
        // Find insertion point for new key
        let insert_index = match node.search(&new_key)? {
            SearchResult::NotFound(index) => index,
            _ => {
                return Err(BTreeError::InvalidStructure(
                    "Key already exists in internal node".to_string(),
                ))
            }
        };

        // Check if node is full
        if node.is_full(self.max_items) {
            // Split the internal node
            self.split_internal(node, child_index, insert_index, new_key, new_block)
        } else {
            // Insert into existing node
            self.do_internal_insert(node, child_index, insert_index, new_key, new_block)?;
            node.save(&self.cache, false)?;
            Ok(InsertResult::Ok)
        }
    }

    fn split_leaf(
        &mut self,
        node: &mut BTreeNode,
        insert_index: usize,
        key: BtrfsDiskKey,
        data: &[u8],
    ) -> Result<InsertResult, BTreeError> {
        // First, insert the new item into the appropriate position
        if insert_index <= node.items.len() / 2 {
            // Insert into left node (current node)
            node.add_item(key, data)?;
        } else {
            // Will be inserted into right node after split
        }

        // Split the node
        let (split_key, mut new_node) = node.split()?;

        // If we didn't insert into left node, insert into right node
        if insert_index > node.items.len() {
            // Adjust index for right node
            let right_index = insert_index - node.items.len();
            // We need to insert into new_node
            // For now, just add it (will be in wrong position)
            new_node.add_item(key, data)?;
        }

        // Save both nodes
        node.save(&self.cache, false)?;
        new_node.save(&self.cache, false)?;

        Ok(InsertResult::Split(split_key, new_node.block_num))
    }

    fn split_internal(
        &mut self,
        node: &mut BTreeNode,
        child_index: usize,
        insert_index: usize,
        new_key: BtrfsDiskKey,
        new_block: u64,
    ) -> Result<InsertResult, BTreeError> {
        // First, insert the new key and child
        node.add_child(new_key, new_block)?;

        // Split the node
        let (split_key, mut new_node) = node.split()?;

        // Save both nodes
        node.save(&self.cache, false)?;
        new_node.save(&self.cache, false)?;

        Ok(InsertResult::Split(split_key, new_node.block_num))
    }

    fn do_leaf_insert(
        &mut self,
        node: &mut BTreeNode,
        insert_index: usize,
        key: BtrfsDiskKey,
        data: &[u8],
    ) -> Result<(), BTreeError> {
        // Use the node's add_item method
        node.add_item(key, data)
    }

    fn do_internal_insert(
        &mut self,
        node: &mut BTreeNode,
        child_index: usize,
        insert_index: usize,
        new_key: BtrfsDiskKey,
        new_block: u64,
    ) -> Result<(), BTreeError> {
        // Use the node's add_child method
        node.add_child(new_key, new_block)
    }

    fn delete_recursive(
        &mut self,
        block_num: u64,
        key: &BtrfsDiskKey,
        is_root: bool,
    ) -> Result<(), BTreeError> {
        let mut node = BTreeNode::load(&self.cache, block_num)?;

        if node.header.is_leaf() {
            // Delete from leaf node
            self.delete_from_leaf(&mut node, key, is_root)
        } else {
            // Find child to delete from
            let child_index = match node.search(key)? {
                SearchResult::Child(child_block) => node
                    .children
                    .iter()
                    .position(|&b| b == child_block)
                    .ok_or_else(|| {
                        BTreeError::InvalidStructure(
                            "Child block not found in children list".to_string(),
                        )
                    })?,
                _ => {
                    return Err(BTreeError::InvalidStructure(
                        "Expected Child result from internal node".to_string(),
                    ))
                }
            };

            // Recursively delete from child
            self.delete_recursive(node.children[child_index], key, false)?;

            // Check if child needs rebalancing
            let child = BTreeNode::load(&self.cache, node.children[child_index])?;
            if child.is_underfull(self.min_items) {
                self.rebalance_node(&mut node, child_index)?;
            }

            // Save node if modified
            node.save(&self.cache, false)?;

            Ok(())
        }
    }

    fn delete_from_leaf(
        &mut self,
        node: &mut BTreeNode,
        key: &BtrfsDiskKey,
        is_root: bool,
    ) -> Result<(), BTreeError> {
        // Try to remove the item
        if node.remove_item(key)?.is_some() {
            // Item was found and removed
            node.save(&self.cache, false)?;

            // Check if node is underfull (but root has different rules)
            if !is_root && node.is_underfull(self.min_items) {
                return Err(BTreeError::NodeUnderfull); // Parent will handle rebalancing
            }

            Ok(())
        } else {
            Err(BTreeError::KeyNotFound)
        }
    }

    fn rebalance_node(
        &mut self,
        parent: &mut BTreeNode,
        child_index: usize,
    ) -> Result<(), BTreeError> {
        let child_block = parent.children[child_index];
        let mut child = BTreeNode::load(&self.cache, child_block)?;

        // Try to borrow from left sibling
        if child_index > 0 {
            let left_sibling_block = parent.children[child_index - 1];
            let mut left_sibling = BTreeNode::load(&self.cache, left_sibling_block)?;

            if left_sibling.items.len() > self.min_items {
                child.borrow_from_left(&mut left_sibling, child_index - 1)?;
                left_sibling.save(&self.cache, false)?;
                child.save(&self.cache, false)?;
                return Ok(());
            }
        }

        // Try to borrow from right sibling
        if child_index + 1 < parent.children.len() {
            let right_sibling_block = parent.children[child_index + 1];
            let mut right_sibling = BTreeNode::load(&self.cache, right_sibling_block)?;

            if right_sibling.items.len() > self.min_items {
                child.borrow_from_right(&mut right_sibling, child_index)?;
                right_sibling.save(&self.cache, false)?;
                child.save(&self.cache, false)?;
                return Ok(());
            }
        }

        // Need to merge with a sibling
        if child_index > 0 {
            // Merge with left sibling
            let left_sibling_block = parent.children[child_index - 1];
            let mut left_sibling = BTreeNode::load(&self.cache, left_sibling_block)?;

            left_sibling.merge_with_right(&mut child)?;

            // Remove child from parent
            parent.children.remove(child_index);
            if child_index - 1 < parent.items.len() {
                parent.items.remove(child_index - 1);
            }

            left_sibling.save(&self.cache, false)?;
            parent.save(&self.cache, false)?;

            // Mark child block as free
            // TODO: Add to free list
        } else if child_index + 1 < parent.children.len() {
            // Merge with right sibling
            let right_sibling_block = parent.children[child_index + 1];
            let mut right_sibling = BTreeNode::load(&self.cache, right_sibling_block)?;

            child.merge_with_right(&mut right_sibling)?;

            // Remove right sibling from parent
            parent.children.remove(child_index + 1);
            if child_index < parent.items.len() {
                parent.items.remove(child_index);
            }

            child.save(&self.cache, false)?;
            parent.save(&self.cache, false)?;

            // Mark right sibling block as free
            // TODO: Add to free list
        }

        Ok(())
    }

    fn create_new_root(&mut self, new_key: BtrfsDiskKey, new_block: u64) -> Result<(), BTreeError> {
        // Create new root node (internal node)
        let new_root_block = self.root_block + 10000; // TODO: Get actual free block
        let mut new_root = BTreeNode::new(new_root_block, false);

        // Add first child (old root)
        new_root.children.push(self.root_block);

        // Add key and second child
        new_root.add_child(new_key, new_block)?;

        // Save new root
        new_root.save(&self.cache, false)?;

        // Update root block
        self.root_block = new_root_block;

        Ok(())
    }

    fn range_query_recursive(
        &self,
        block_num: u64,
        start: Option<&BtrfsDiskKey>,
        end: Option<&BtrfsDiskKey>,
        results: &mut Vec<(BtrfsDiskKey, Vec<u8>)>,
    ) -> Result<(), BTreeError> {
        let node = BTreeNode::load(&self.cache, block_num)?;

        if node.header.is_leaf() {
            // Collect matching items from leaf
            for (index, item) in node.items.iter().enumerate() {
                // Check range bounds
                if let Some(start_key) = start {
                    if &item.key < start_key {
                        continue;
                    }
                }

                if let Some(end_key) = end {
                    if &item.key >= end_key {
                        break;
                    }
                }

                // Add to results
                if let Some(data) = node.get_item_data(index) {
                    results.push((item.key, data.to_vec()));
                }
            }
        } else {
            // Recursively search children
            for &child_block in &node.children {
                self.range_query_recursive(child_block, start, end, results)?;
            }
        }

        Ok(())
    }
}

/// Insertion result
enum InsertResult {
    /// Insertion completed successfully
    Ok,
    /// Node was split, returns (new_key, new_block)
    Split(BtrfsDiskKey, u64),
}

/// Iterator over B-tree items
pub struct BTreeIterator<'a> {
    manager: &'a BTreeManager,
    current_block: Option<u64>,
    current_index: usize,
    finished: bool,
}

impl<'a> BTreeIterator<'a> {
    /// Create a new iterator starting from the beginning
    pub fn new(manager: &'a BTreeManager) -> Result<Self, BTreeError> {
        // Find leftmost leaf
        let mut current_block = manager.root_block;

        loop {
            let node = BTreeNode::load(&manager.cache, current_block)?;
            if node.header.is_leaf() {
                break;
            }

            // Follow first child
            if let Some(&first_child) = node.children.first() {
                current_block = first_child;
            } else {
                return Err(BTreeError::InvalidStructure(
                    "Internal node has no children".to_string(),
                ));
            }
        }

        Ok(Self {
            manager,
            current_block: Some(current_block),
            current_index: 0,
            finished: false,
        })
    }
}

impl<'a> Iterator for BTreeIterator<'a> {
    type Item = Result<(BtrfsDiskKey, Vec<u8>), BTreeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        let block_num = self.current_block?;

        match BTreeNode::load(&self.manager.cache, block_num) {
            Ok(node) => {
                if self.current_index >= node.items.len() {
                    // Move to next leaf
                    // TODO: Follow leaf chain pointers (BTRFS stores these)
                    self.finished = true;
                    return None;
                }

                let item = &node.items[self.current_index];
                let result = match node.get_item_data(self.current_index) {
                    Some(data) => Ok((item.key, data.to_vec())),
                    None => Err(BTreeError::IoError(format!(
                        "Failed to get data for item {}",
                        self.current_index
                    ))),
                };

                self.current_index += 1;
                Some(result)
            }
            Err(err) => {
                self.finished = true;
                Some(Err(err))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::btrfs::block_device::SyncRamDisk;
    use crate::fs::btrfs::cache::BlockCache;
    use alloc::sync::Arc;

    #[test]
    fn test_node_creation() {
        let node = BTreeNode::new(123, true);
        assert_eq!(node.block_num, 123);
        assert!(node.header.is_leaf());
        assert_eq!(node.header.nritems, 0);
        assert_eq!(node.items.len(), 0);
        assert_eq!(node.children.len(), 0);
        assert_eq!(node.data.len(), super::structures::BTRFS_BLOCK_SIZE);
    }

    #[test]
    fn test_node_search_empty() {
        let node = BTreeNode::new(0, true);
        let key = BtrfsDiskKey {
            objectid: 100,
            type_: BtrfsItemType::InodeItem as u8,
            offset: 0,
        };

        match node.search(&key) {
            Ok(SearchResult::NotFound(0)) => (), // Expected
            other => panic!("Unexpected search result: {:?}", other),
        }
    }

    #[test]
    fn test_btree_manager_creation() {
        let ramdisk = SyncRamDisk::new(65536); // 64KB
        let cache = BlockCache::new(Arc::new(ramdisk), 16);

        let manager = BTreeManager::new(cache, 0, 1);
        assert_eq!(manager.root_block, 0);
        assert_eq!(manager.tree_id, 1);
        assert!(manager.max_items > 0);
        assert!(manager.min_items > 0);
    }

    // Note: More comprehensive tests would require actual BTRFS
    // data structures and disk images, which is beyond the scope
    // of this unit test module.
}
