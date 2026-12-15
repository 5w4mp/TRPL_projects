//! A small, safe, singly linked list for learning and interview practice.
//!
//! In Java, a node usually stores a reference to the next node. In Rust, this
//! version stores `Option<Box<Node<T>>>`: `None` means "there is no next node",
//! and `Some(Box::new(...))` means "there is a next node on the heap". The
//! `Box` also expresses that each node has exactly one owner: the node before it.

/// A singly linked list that owns its nodes.
///
/// The list owns the first node (`head`); each node owns the next one. This
/// ownership chain is why dropping the list normally drops all of its nodes.
pub struct LinkedList<T> {
    head: Link<T>,
    len: usize,
}

/// A link is either empty (`None`) or points to a boxed node (`Some`).
///
/// This is the Rust equivalent of a nullable node reference, but `Option`
/// makes the empty case explicit in the type system.
type Link<T> = Option<Box<Node<T>>>;

/// One element in the chain. Kept private so callers use the list's methods
/// rather than changing links in ways that could break the list.
struct Node<T> {
    elem: T,
    next: Link<T>,
}

impl<T> LinkedList<T> {
    /// Make an empty list.
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }

    /// Return the number of elements. This is O(1) because we track the count.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Tell whether the list has no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Borrow the first element without removing it.
    ///
    /// `&T` is a shared borrow: the caller can read the value, but cannot move
    /// it out of the list or change it through this reference.
    pub fn front(&self) -> Option<&T> {
        self.head.as_deref().map(|node| &node.elem)
    }

    /// Borrow the first element mutably, if present.
    pub fn front_mut(&mut self) -> Option<&mut T> {
        self.head.as_deref_mut().map(|node| &mut node.elem)
    }

    /// Add an element at the front. This is O(1).
    pub fn push_front(&mut self, elem: T) {
        // `take()` moves the old head out and leaves `None` behind. The new
        // node then takes ownership of that old chain as its `next` link.
        let old_head = self.head.take();
        self.head = Some(Box::new(Node {
            elem,
            next: old_head,
        }));
        self.len += 1;
    }

    /// Remove and return the first element, or `None` if the list is empty.
    pub fn pop_front(&mut self) -> Option<T> {
        // Take ownership of the head so we can safely move out its value and
        // make its successor the new head.
        self.head.take().map(|mut old_head| {
            self.head = old_head.next.take();
            self.len -= 1;
            old_head.elem
        })
    }

    /// Add an element at the end. This is O(n), since a singly linked list
    /// without a tail pointer must walk from the head to the final node.
    pub fn push_back(&mut self, elem: T) {
        // `link` points to the place where the next node should be attached.
        // It starts at the head slot, then advances through each node's `next`.
        let mut link = &mut self.head;
        while let Some(node) = link {
            link = &mut node.next;
        }

        *link = Some(Box::new(Node { elem, next: None }));
        self.len += 1;
    }

    /// Reverse the links in place. This is O(n) time and O(1) extra space.
    pub fn reverse(&mut self) {
        let mut current = self.head.take();
        let mut reversed = None;

        while let Some(mut node) = current {
            // Save the rest of the original chain before changing this link.
            current = node.next.take();
            // Point this node backward to the already-reversed part.
            node.next = reversed;
            reversed = Some(node);
        }

        self.head = reversed;
        // The number of nodes did not change, so `len` stays the same.
    }

    /// Visit each element from front to back without taking ownership.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// An iterator that borrows values from a list.
pub struct Iter<'a, T> {
    // The next node to visit. This reference cannot outlive the list.
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            // Advance before returning the current value. `as_deref()` turns
            // `Option<&Box<Node<T>>>` into the simpler `Option<&Node<T>>`.
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // A long chain would otherwise be dropped recursively (node, then its
        // next node, and so on). Taking one link at a time makes destruction
        // iterative and avoids using the call stack for the whole list.
        let mut next = self.head.take();
        while let Some(mut node) = next {
            next = node.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LinkedList;

    #[test]
    fn basic_operations_and_empty_cases() {
        let mut list = LinkedList::new();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.front(), None);
        assert_eq!(list.pop_front(), None);

        list.push_front(2);
        list.push_front(1);
        list.push_back(3);

        assert_eq!(list.front(), Some(&1));
        assert_eq!(list.len(), 3);
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(3));
        assert!(list.is_empty());
    }

    #[test]
    fn can_mutate_front_and_reverse() {
        let mut list = LinkedList::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);

        if let Some(first) = list.front_mut() {
            *first = 10;
        }
        list.reverse();

        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![3, 2, 10]);
        assert_eq!(list.len(), 3);
    }
}
