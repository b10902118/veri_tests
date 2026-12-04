#![forbid(unsafe_code)]

/// A fixed-capacity, first-in, first-out queue.
///
/// Pushing into a full buffer returns the value to the caller.
/// Pushing, popping, and peeking take O(1) time.
///
/// ```
/// use sample_ringbuffer::RingBuffer;
///
/// let mut buffer = RingBuffer::new(2);
/// assert_eq!(buffer.push("a"), Ok(()));
/// assert_eq!(buffer.push("b"), Ok(()));
/// assert_eq!(buffer.push("c"), Err("c"));
/// assert_eq!(buffer.pop(), Some("a"));
/// assert_eq!(buffer.push("c"), Ok(()));
/// assert_eq!(buffer.front(), Some(&"b"));
/// assert_eq!(buffer.pop(), Some("b"));
/// assert_eq!(buffer.pop(), Some("c"));
/// assert_eq!(buffer.pop(), None);
/// ```
pub struct RingBuffer<T> {
    slots: Box<[Option<T>]>,
    head: usize,
    len: usize,
}

impl<T> RingBuffer<T> {
    /// Creates an empty buffer with room for `capacity` values.
    ///
    /// A zero-capacity buffer is both empty and full.
    pub fn new(capacity: usize) -> Self {
        Self {
            slots: (0..capacity).map(|_| None).collect(),
            head: 0,
            len: 0,
        }
    }

    /// Returns the maximum number of values the buffer can hold.
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Returns the number of values in the buffer.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the buffer has no values.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns whether the buffer has no room for another value.
    pub fn is_full(&self) -> bool {
        self.len == self.capacity()
    }

    /// Adds a value to the back, or returns it if the buffer is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.is_full() {
            return Err(value);
        }

        let tail = (self.head + self.len) % self.capacity();
        self.slots[tail] = Some(value);
        self.len += 1;
        Ok(())
    }

    /// Removes and returns the oldest value, if any.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let value = self.slots[self.head].take();
        self.head = (self.head + 1) % self.capacity();
        self.len -= 1;
        value
    }

    /// Borrows the oldest value, if any.
    pub fn front(&self) -> Option<&T> {
        self.slots.get(self.head).and_then(Option::as_ref)
    }
}
