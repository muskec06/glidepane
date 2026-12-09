//! Reactive values. A [`Signal`] lives in a [`Store`]; every change bumps its
//! version. Code that reads signals through a [`Tracker`] records what it
//! read, so it can be re-run only when one of those signals changed.

use std::any::Any;
use std::cell::RefCell;
use std::marker::PhantomData;

/// Handle to a value in a [`Store`].
pub struct Signal<T> {
    id: usize,
    _t: PhantomData<fn() -> T>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Signal<T> {}

impl<T> std::fmt::Debug for Signal<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Signal({})", self.id)
    }
}

impl<T> Signal<T> {
    pub fn id(&self) -> usize {
        self.id
    }
}

#[derive(Default)]
pub struct Store {
    values: Vec<Box<dyn Any>>,
    versions: Vec<u64>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn signal<T: 'static>(&mut self, value: T) -> Signal<T> {
        self.values.push(Box::new(value));
        self.versions.push(0);
        Signal { id: self.values.len() - 1, _t: PhantomData }
    }

    pub fn get<T: 'static>(&self, s: Signal<T>) -> &T {
        self.values[s.id].downcast_ref().expect("signal type")
    }

    /// Sets the value; the version only advances when the value differs.
    pub fn set<T: PartialEq + 'static>(&mut self, s: Signal<T>, value: T) {
        let slot = self.values[s.id].downcast_mut::<T>().expect("signal type");
        if *slot != value {
            *slot = value;
            self.versions[s.id] += 1;
        }
    }

    pub fn version(&self, id: usize) -> u64 {
        self.versions[id]
    }
}

/// Reads signals and remembers which ones were read.
pub struct Tracker<'a> {
    store: &'a Store,
    deps: RefCell<Vec<usize>>,
}

impl<'a> Tracker<'a> {
    pub fn new(store: &'a Store) -> Self {
        Self { store, deps: RefCell::new(Vec::new()) }
    }

    pub fn get<T: 'static>(&self, s: Signal<T>) -> &'a T {
        self.deps.borrow_mut().push(s.id);
        self.store.get(s)
    }

    /// The signals read so far with their current versions, without repeats.
    pub fn into_deps(self) -> Vec<(usize, u64)> {
        let mut ids = self.deps.into_inner();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().map(|id| (id, self.store.version(id))).collect()
    }
}

/// True if any recorded dependency changed since it was recorded.
pub fn stale(store: &Store, deps: &[(usize, u64)]) -> bool {
    deps.iter().any(|&(id, v)| store.version(id) != v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_records_reads_and_staleness() {
        let mut st = Store::new();
        let a = st.signal(1.0f64);
        let b = st.signal(String::from("x"));
        let t = Tracker::new(&st);
        assert_eq!(*t.get(a) + *t.get(a), 2.0);
        let deps = t.into_deps();
        assert_eq!(deps, vec![(a.id(), 0)]);
        st.set(b, "y".into());
        assert!(!stale(&st, &deps), "b was not read");
        st.set(a, 1.0);
        assert!(!stale(&st, &deps), "same value");
        st.set(a, 2.0);
        assert!(stale(&st, &deps));
    }
}
