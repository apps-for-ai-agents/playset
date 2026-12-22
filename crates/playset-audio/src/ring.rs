use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Shared<T> {
    buf: Box<[UnsafeCell<MaybeUninit<T>>]>,
    head: AtomicUsize,
    tail: AtomicUsize,
}

unsafe impl<T: Send> Sync for Shared<T> {}
unsafe impl<T: Send> Send for Shared<T> {}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let cap = self.buf.len();
        let mut h = *self.head.get_mut();
        let t = *self.tail.get_mut();
        while h != t {
            unsafe { (*self.buf[h % cap].get()).assume_init_drop() };
            h = h.wrapping_add(1);
        }
    }
}

pub struct Producer<T> {
    s: Arc<Shared<T>>,
}

pub struct Consumer<T> {
    s: Arc<Shared<T>>,
}

pub fn ring<T: Send>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    let cap = capacity.max(2);
    let buf = (0..cap).map(|_| UnsafeCell::new(MaybeUninit::uninit())).collect::<Vec<_>>().into_boxed_slice();
    let s = Arc::new(Shared { buf, head: AtomicUsize::new(0), tail: AtomicUsize::new(0) });
    (Producer { s: s.clone() }, Consumer { s })
}

impl<T: Send> Producer<T> {
    pub fn push(&mut self, v: T) -> Result<(), T> {
        let cap = self.s.buf.len();
        let t = self.s.tail.load(Ordering::Relaxed);
        let h = self.s.head.load(Ordering::Acquire);
        if t.wrapping_sub(h) >= cap {
            return Err(v);
        }
        unsafe { (*self.s.buf[t % cap].get()).write(v) };
        self.s.tail.store(t.wrapping_add(1), Ordering::Release);
        Ok(())
    }
    pub fn len(&self) -> usize {
        self.s.tail.load(Ordering::Acquire).wrapping_sub(self.s.head.load(Ordering::Acquire))
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Send> Consumer<T> {
    pub fn pop(&mut self) -> Option<T> {
        let cap = self.s.buf.len();
        let h = self.s.head.load(Ordering::Relaxed);
        let t = self.s.tail.load(Ordering::Acquire);
        if h == t {
            return None;
        }
        let v = unsafe { (*self.s.buf[h % cap].get()).assume_init_read() };
        self.s.head.store(h.wrapping_add(1), Ordering::Release);
        Some(v)
    }
}
