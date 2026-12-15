use std::collections::VecDeque;

// Each node stores one number and optional links to smaller (left) and larger (right) nodes.
// Box gives each child a place on the heap; Option means a child may be missing.
#[derive(Debug, PartialEq, Eq)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Node {
    fn new(value: i32) -> Self {
        Self {
            value,
            left: None,
            right: None,
        }
    }
}

// A binary search tree (BST) keeps smaller values left and larger values right.
// This simple version ignores duplicate values.
#[derive(Debug, Default)]
struct BinarySearchTree {
    root: Option<Box<Node>>,
}

impl BinarySearchTree {
    fn new() -> Self {
        Self::default()
    }

    fn insert(&mut self, value: i32) {
        insert_node(&mut self.root, value);
    }

    fn contains(&self, value: i32) -> bool {
        contains_node(&self.root, value)
    }

    fn inorder(&self) -> Vec<i32> {
        let mut values = Vec::new();
        inorder_node(&self.root, &mut values);
        values
    }

    fn preorder(&self) -> Vec<i32> {
        let mut values = Vec::new();
        preorder_node(&self.root, &mut values);
        values
    }

    fn postorder(&self) -> Vec<i32> {
        let mut values = Vec::new();
        postorder_node(&self.root, &mut values);
        values
    }

    fn level_order(&self) -> Vec<Vec<i32>> {
        level_order(&self.root)
    }

    fn height(&self) -> usize {
        height(&self.root)
    }

    fn is_valid_bst(&self) -> bool {
        is_valid_bst(&self.root, None, None)
    }
}

fn main() {
    let mut tree = BinarySearchTree::new();
    // The first value becomes the root. Later values find a place by comparing as they go.
    for value in [8, 3, 10, 1, 6, 14, 4, 7, 13] {
        tree.insert(value);
    }

    println!("Sorted (inorder) values: {:?}", tree.inorder());
    println!("Preorder: {:?}", tree.preorder());
    println!("Postorder: {:?}", tree.postorder());
    println!("Level by level: {:?}", tree.level_order());
    println!("Contains 6: {}", tree.contains(6));
    println!("Tree height in nodes: {}", tree.height());
    println!("Is a valid BST: {}", tree.is_valid_bst());
    println!(
        "Lowest common ancestor of 1 and 7: {:?}",
        lowest_common_ancestor_bst(&tree.root, 1, 7)
    );
}

// Recursively walk down the tree until we find an empty child slot.
fn insert_node(node: &mut Option<Box<Node>>, value: i32) {
    match node {
        None => *node = Some(Box::new(Node::new(value))),
        Some(current) if value < current.value => insert_node(&mut current.left, value),
        Some(current) if value > current.value => insert_node(&mut current.right, value),
        Some(_) => {} // Equal value: this example's BST policy is to ignore duplicates.
    }
}

fn contains_node(node: &Option<Box<Node>>, target: i32) -> bool {
    match node {
        None => false, // Reached an empty spot, so the value is not in the tree.
        Some(current) if target == current.value => true,
        Some(current) if target < current.value => contains_node(&current.left, target),
        Some(current) => contains_node(&current.right, target),
    }
}

// Inorder means left subtree, current node, right subtree. For a BST this is sorted order.
fn inorder_node(node: &Option<Box<Node>>, output: &mut Vec<i32>) {
    if let Some(current) = node {
        inorder_node(&current.left, output);
        output.push(current.value);
        inorder_node(&current.right, output);
    }
}

// Preorder means current node first, then left subtree, then right subtree.
fn preorder_node(node: &Option<Box<Node>>, output: &mut Vec<i32>) {
    if let Some(current) = node {
        output.push(current.value);
        preorder_node(&current.left, output);
        preorder_node(&current.right, output);
    }
}

// Postorder means visit both children before the current node.
fn postorder_node(node: &Option<Box<Node>>, output: &mut Vec<i32>) {
    if let Some(current) = node {
        postorder_node(&current.left, output);
        postorder_node(&current.right, output);
        output.push(current.value);
    }
}

// Breadth-first traversal uses a queue. We process all nodes at one depth before the next.
fn level_order(root: &Option<Box<Node>>) -> Vec<Vec<i32>> {
    let mut levels = Vec::new();
    let Some(root_node) = root.as_deref() else {
        return levels; // An empty tree has no levels.
    };

    let mut queue = VecDeque::new();
    queue.push_back(root_node);

    while !queue.is_empty() {
        let nodes_on_this_level = queue.len();
        let mut current_level = Vec::with_capacity(nodes_on_this_level);

        for _ in 0..nodes_on_this_level {
            let node = queue.pop_front().expect("the queue has this many nodes");
            current_level.push(node.value);
            if let Some(left) = node.left.as_deref() {
                queue.push_back(left);
            }
            if let Some(right) = node.right.as_deref() {
                queue.push_back(right);
            }
        }

        levels.push(current_level);
    }

    levels
}

// Height is measured in nodes: an empty tree is 0, and a single-node tree is 1.
fn height(node: &Option<Box<Node>>) -> usize {
    match node {
        None => 0,
        Some(current) => 1 + height(&current.left).max(height(&current.right)),
    }
}

// Check the full ancestor range, not just each node's immediate children.
// The i64 bounds let us safely check every possible i32 value, including i32::MIN/MAX.
fn is_valid_bst(node: &Option<Box<Node>>, lower: Option<i64>, upper: Option<i64>) -> bool {
    let Some(current) = node else {
        return true; // An empty subtree cannot violate the ordering rule.
    };

    let value = i64::from(current.value);
    if lower.is_some_and(|minimum| value <= minimum)
        || upper.is_some_and(|maximum| value >= maximum)
    {
        return false;
    }

    is_valid_bst(&current.left, lower, Some(value))
        && is_valid_bst(&current.right, Some(value), upper)
}

// In a BST, the first node between the two target values is their lowest common ancestor.
// This returns None if either target is missing, which is useful in interview problems.
fn lowest_common_ancestor_bst(root: &Option<Box<Node>>, first: i32, second: i32) -> Option<i32> {
    let root_node = root.as_deref()?;
    if !contains_node(root, first) || !contains_node(root, second) {
        return None;
    }

    let low = first.min(second);
    let high = first.max(second);
    let mut current = root_node;

    loop {
        if high < current.value {
            current = current.left.as_deref()?;
        } else if low > current.value {
            current = current.right.as_deref()?;
        } else {
            return Some(current.value); // The targets split here, or one target is this node.
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_tree() -> BinarySearchTree {
        let mut tree = BinarySearchTree::new();
        for value in [8, 3, 10, 1, 6, 14, 4, 7, 13] {
            tree.insert(value);
        }
        tree
    }

    #[test]
    fn searches_and_traverses() {
        let tree = example_tree();
        assert!(tree.contains(6));
        assert!(!tree.contains(99));
        assert_eq!(tree.inorder(), vec![1, 3, 4, 6, 7, 8, 10, 13, 14]);
        assert_eq!(tree.preorder(), vec![8, 3, 1, 6, 4, 7, 10, 14, 13]);
        assert_eq!(tree.postorder(), vec![1, 4, 7, 6, 3, 13, 14, 10, 8]);
        assert_eq!(
            tree.level_order(),
            vec![vec![8], vec![3, 10], vec![1, 6, 14], vec![4, 7, 13]]
        );
        assert_eq!(tree.height(), 4);
        assert!(tree.is_valid_bst());
    }

    #[test]
    fn handles_empty_tree_and_lca() {
        let empty = BinarySearchTree::new();
        assert_eq!(empty.height(), 0);
        assert_eq!(empty.inorder(), Vec::<i32>::new());
        assert_eq!(lowest_common_ancestor_bst(&empty.root, 1, 2), None);

        let tree = example_tree();
        assert_eq!(lowest_common_ancestor_bst(&tree.root, 1, 7), Some(3));
        assert_eq!(lowest_common_ancestor_bst(&tree.root, 4, 99), None);
    }

    #[test]
    fn ignores_duplicate_values() {
        let mut tree = BinarySearchTree::new();
        tree.insert(5);
        tree.insert(5);
        assert_eq!(tree.inorder(), vec![5]);
    }
}
