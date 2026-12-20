use cargo_snippet::snippet;

#[snippet(prefix = "use mod_heapless::*;")]
pub mod mod_heapless {
    use std::borrow::Borrow;
    use std::fmt;
    use std::hash::{Hash, Hasher};
    use std::mem::{self, MaybeUninit};
    use std::ops::{Deref, DerefMut, Index};
    use std::{ptr, slice};

    /// 最大 `N` 個の要素をインラインに保持する可変長配列。
    pub struct HeaplessVec<T, const N: usize> {
        // buf[..len] のみが初期化済みの T を所有する。
        buf: [MaybeUninit<T>; N],
        len: usize,
    }

    /// 最大 2 個の要素を保持する可変長配列。
    pub type HeaplessVec2<T> = HeaplessVec<T, 2>;
    /// 最大 3 個の要素を保持する可変長配列。
    pub type HeaplessVec3<T> = HeaplessVec<T, 3>;
    /// 最大 4 個の要素を保持する可変長配列。
    pub type HeaplessVec4<T> = HeaplessVec<T, 4>;
    /// 最大 5 個の要素を保持する可変長配列。
    pub type HeaplessVec5<T> = HeaplessVec<T, 5>;

    impl<T, const N: usize> HeaplessVec<T, N> {
        /// 空の配列を作る。`O(1)`。
        pub const fn new() -> Self {
            Self {
                buf: [const { MaybeUninit::uninit() }; N],
                len: 0,
            }
        }

        /// 要素数を返す。`O(1)`。
        pub const fn len(&self) -> usize {
            self.len
        }

        /// 容量 `N` を返す。`O(1)`。
        pub const fn capacity(&self) -> usize {
            N
        }

        /// 要素がなければ `true` を返す。`O(1)`。
        pub const fn is_empty(&self) -> bool {
            self.len == 0
        }

        /// 要素数が容量に達していれば `true` を返す。`O(1)`。
        pub const fn is_full(&self) -> bool {
            self.len == N
        }

        /// 要素を共有スライスとして借りる。`O(1)`。
        pub fn as_slice(&self) -> &[T] {
            // SAFETY: MaybeUninit<T> は T と同じサイズとアラインメントを持ち、先頭 len 個は初期化済み。
            unsafe { slice::from_raw_parts(self.buf.as_ptr().cast(), self.len) }
        }

        /// 要素を可変スライスとして借りる。`O(1)`。
        pub fn as_mut_slice(&mut self) -> &mut [T] {
            // SAFETY: 先頭 len 個は初期化済みで、&mut self がその範囲を排他的に借りる。
            unsafe { slice::from_raw_parts_mut(self.buf.as_mut_ptr().cast(), self.len) }
        }

        /// 末尾に要素を追加する。満杯なら受け取った要素を `Err` で返す。`O(1)`。
        pub fn push(&mut self, value: T) -> Result<(), T> {
            if self.is_full() {
                return Err(value);
            }
            self.buf[self.len].write(value);
            self.len += 1;
            Ok(())
        }

        /// 末尾の要素を取り出す。空なら `None` を返す。`O(1)`。
        pub fn pop(&mut self) -> Option<T> {
            if self.is_empty() {
                return None;
            }
            self.len -= 1;
            // SAFETY: 直前まで初期化済みだった末尾を読み出し、所有範囲から外している。
            Some(unsafe { self.buf[self.len].assume_init_read() })
        }

        /// `index` に要素を挿入する。満杯なら受け取った要素を `Err` で返す。
        ///
        /// 要素数を `L` とし、最悪 `O(L)`。`index > L` ならパニックする。
        pub fn insert(&mut self, index: usize, value: T) -> Result<(), T> {
            assert!(index <= self.len, "挿入位置が要素数を超えている");
            if self.is_full() {
                return Err(value);
            }
            self.buf[index..=self.len].rotate_right(1);
            self.buf[index].write(value);
            self.len += 1;
            Ok(())
        }

        /// `index` の要素を取り出し、後続の要素を詰める。
        ///
        /// 要素数を `L` とし、最悪 `O(L)`。`index >= L` ならパニックする。
        pub fn remove(&mut self, index: usize) -> T {
            assert!(index < self.len, "削除位置が要素の範囲外");
            self.buf[index..self.len].rotate_left(1);
            self.pop().unwrap()
        }

        /// `index` の要素を取り出し、空いた位置を末尾の要素で埋める。
        ///
        /// `O(1)`。`index` が要素の範囲外ならパニックする。
        pub fn swap_remove(&mut self, index: usize) -> T {
            assert!(index < self.len, "削除位置が要素の範囲外");
            self.buf.swap(index, self.len - 1);
            self.pop().unwrap()
        }

        /// 先頭 `len` 個までを残し、残りを破棄する。要素数が `len` 以下なら何もしない。
        ///
        /// 破棄する要素数を `R` とし、要素ごとの破棄を定数時間とすると `O(R)`。
        pub fn truncate(&mut self, len: usize) {
            if len >= self.len {
                return;
            }
            let removed = self.len - len;
            self.len = len;
            // SAFETY: 直前まで所有していた末尾の removed 個は初期化済み。
            // 所有範囲を先に縮め、スライスとして破棄することで、要素の Drop がパニックしても重複して破棄しない。
            unsafe {
                let tail = self.buf.as_mut_ptr().add(len).cast::<T>();
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(tail, removed));
            }
        }

        /// 全要素を破棄する。要素数を `L` とし、要素ごとの破棄を定数時間とすると `O(L)`。
        pub fn clear(&mut self) {
            self.truncate(0);
        }
    }

    impl<T, const N: usize> Drop for HeaplessVec<T, N> {
        fn drop(&mut self) {
            self.clear();
        }
    }

    impl<T, const N: usize> Default for HeaplessVec<T, N> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T: Clone, const N: usize> Clone for HeaplessVec<T, N> {
        fn clone(&self) -> Self {
            let mut cloned = Self::new();
            for value in self {
                let _ = cloned.push(value.clone());
            }
            cloned
        }
    }

    impl<T: fmt::Debug, const N: usize> fmt::Debug for HeaplessVec<T, N> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.as_slice().fmt(f)
        }
    }

    impl<T: PartialEq, const N: usize> PartialEq for HeaplessVec<T, N> {
        fn eq(&self, other: &Self) -> bool {
            self.as_slice() == other.as_slice()
        }
    }

    impl<T: Eq, const N: usize> Eq for HeaplessVec<T, N> {}

    impl<T: Hash, const N: usize> Hash for HeaplessVec<T, N> {
        fn hash<H: Hasher>(&self, state: &mut H) {
            self.as_slice().hash(state);
        }
    }

    impl<T, const N: usize> Deref for HeaplessVec<T, N> {
        type Target = [T];

        fn deref(&self) -> &Self::Target {
            self.as_slice()
        }
    }

    impl<T, const N: usize> DerefMut for HeaplessVec<T, N> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            self.as_mut_slice()
        }
    }

    impl<'a, T, const N: usize> IntoIterator for &'a HeaplessVec<T, N> {
        type Item = &'a T;
        type IntoIter = slice::Iter<'a, T>;

        fn into_iter(self) -> Self::IntoIter {
            self.iter()
        }
    }

    impl<'a, T, const N: usize> IntoIterator for &'a mut HeaplessVec<T, N> {
        type Item = &'a mut T;
        type IntoIter = slice::IterMut<'a, T>;

        fn into_iter(self) -> Self::IntoIter {
            self.iter_mut()
        }
    }

    /// 最大 `N` 組のキーと値をインラインに保持し、キーを線形探索するマップ。
    #[derive(Clone)]
    pub struct HeaplessLinearMap<K, V, const N: usize> {
        entries: HeaplessVec<(K, V), N>,
    }

    /// 最大 2 組のキーと値を保持する線形探索マップ。
    pub type HeaplessLinearMap2<K, V> = HeaplessLinearMap<K, V, 2>;
    /// 最大 3 組のキーと値を保持する線形探索マップ。
    pub type HeaplessLinearMap3<K, V> = HeaplessLinearMap<K, V, 3>;
    /// 最大 4 組のキーと値を保持する線形探索マップ。
    pub type HeaplessLinearMap4<K, V> = HeaplessLinearMap<K, V, 4>;
    /// 最大 5 組のキーと値を保持する線形探索マップ。
    pub type HeaplessLinearMap5<K, V> = HeaplessLinearMap<K, V, 5>;

    impl<K, V, const N: usize> HeaplessLinearMap<K, V, N> {
        /// 空のマップを作る。`O(1)`。
        pub const fn new() -> Self {
            Self {
                entries: HeaplessVec::new(),
            }
        }

        /// 要素数を返す。`O(1)`。
        pub const fn len(&self) -> usize {
            self.entries.len()
        }

        /// 容量 `N` を返す。`O(1)`。
        pub const fn capacity(&self) -> usize {
            self.entries.capacity()
        }

        /// 要素がなければ `true` を返す。`O(1)`。
        pub const fn is_empty(&self) -> bool {
            self.entries.is_empty()
        }

        /// 要素数が容量に達していれば `true` を返す。`O(1)`。
        pub const fn is_full(&self) -> bool {
            self.entries.is_full()
        }

        /// 挿入順にキーと値への共有参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> + ExactSizeIterator {
            self.into_iter()
        }

        /// 挿入順に 0 から数えて `n` 番目のキーと値への共有参照を返す。範囲外なら `None` を返す。計算量は `O(1)`。
        ///
        /// 既存のキーの値を更新しても位置は変わらない。削除したキーを再挿入すると末尾に入る。
        pub fn nth_entry(&self, n: usize) -> Option<(&K, &V)> {
            self.entries.get(n).map(|(key, value)| (key, value))
        }

        /// キーへの共有参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> + ExactSizeIterator {
            self.iter().map(|(key, _)| key)
        }

        /// 値への共有参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + ExactSizeIterator {
            self.iter().map(|(_, value)| value)
        }

        /// キーへの共有参照と値への可変参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn iter_mut(
            &mut self,
        ) -> impl DoubleEndedIterator<Item = (&K, &mut V)> + ExactSizeIterator {
            self.into_iter()
        }

        /// 値への可変参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn values_mut(
            &mut self,
        ) -> impl DoubleEndedIterator<Item = &mut V> + ExactSizeIterator {
            self.iter_mut().map(|(_, value)| value)
        }

        /// 全要素を破棄する。要素数を `L` とし、要素ごとの破棄を定数時間とすると `O(L)`。
        pub fn clear(&mut self) {
            self.entries.clear();
        }

        fn position<Q: Eq + ?Sized>(&self, key: &Q) -> Option<usize>
        where
            K: Borrow<Q>,
        {
            self.entries
                .iter()
                .position(|(stored, _)| stored.borrow() == key)
        }

        /// キーに対応する値への共有参照を返す。キーがなければ `None` を返す。
        ///
        /// 要素数を `L` とし、キーの比較を定数時間とすると最悪 `O(L)`。
        pub fn get<Q: Eq + ?Sized>(&self, key: &Q) -> Option<&V>
        where
            K: Borrow<Q>,
        {
            self.position(key).map(|index| &self.entries[index].1)
        }

        /// キーに対応する値への可変参照を返す。キーがなければ `None` を返す。
        ///
        /// 要素数を `L` とし、キーの比較を定数時間とすると最悪 `O(L)`。
        pub fn get_mut<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
        where
            K: Borrow<Q>,
        {
            let index = self.position(key)?;
            Some(&mut self.entries[index].1)
        }

        /// キーを含むなら `true` を返す。
        ///
        /// 要素数を `L` とし、キーの比較を定数時間とすると最悪 `O(L)`。
        pub fn contains_key<Q: Eq + ?Sized>(&self, key: &Q) -> bool
        where
            K: Borrow<Q>,
        {
            self.position(key).is_some()
        }

        /// キーと値を追加し、`Ok(None)` を返す。
        ///
        /// 同じキーがあれば、満杯でも値を更新して以前の値を `Ok(Some(_))` で返す。
        /// 新しいキーで満杯なら受け取った組を `Err` で返す。
        /// 要素数を `L` とし、キーの比較と破棄を定数時間とすると最悪 `O(L)`。
        pub fn insert(&mut self, key: K, value: V) -> Result<Option<V>, (K, V)>
        where
            K: Eq,
        {
            if let Some(index) = self.position(&key) {
                return Ok(Some(mem::replace(&mut self.entries[index].1, value)));
            }
            self.entries.push((key, value)).map(|()| None)
        }

        /// キーに対応する要素を取り出して値を返す。キーがなければ `None` を返す。
        ///
        /// 後続の要素を前に詰め、残った要素の挿入順を保つ。
        /// 要素数を `L` とし、キーの比較と破棄を定数時間とすると最悪 `O(L)`。
        pub fn remove<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
        where
            K: Borrow<Q>,
        {
            let index = self.position(key)?;
            let (_, value) = self.entries.remove(index);
            Some(value)
        }
    }

    impl<K: Borrow<Q>, V, Q: Eq + ?Sized, const N: usize> Index<&Q> for HeaplessLinearMap<K, V, N> {
        type Output = V;

        /// キーに対応する値を参照する。キーがなければパニックする。計算量は `get` と同じ。
        fn index(&self, key: &Q) -> &V {
            self.get(key).expect("no entry found for key")
        }
    }

    impl<'a, K, V, const N: usize> IntoIterator for &'a HeaplessLinearMap<K, V, N> {
        type Item = (&'a K, &'a V);
        type IntoIter = std::iter::Map<slice::Iter<'a, (K, V)>, fn(&'a (K, V)) -> Self::Item>;

        fn into_iter(self) -> Self::IntoIter {
            self.entries.iter().map(|(key, value)| (key, value))
        }
    }

    impl<'a, K, V, const N: usize> IntoIterator for &'a mut HeaplessLinearMap<K, V, N> {
        type Item = (&'a K, &'a mut V);
        type IntoIter =
            std::iter::Map<slice::IterMut<'a, (K, V)>, fn(&'a mut (K, V)) -> Self::Item>;

        fn into_iter(self) -> Self::IntoIter {
            self.entries.iter_mut().map(|(key, value)| (&*key, value))
        }
    }

    /// マップを消費してキーと値を取り出すイテレータ。
    pub struct HeaplessLinearMapIntoIter<K, V, const N: usize> {
        entries: HeaplessVec<(K, V), N>,
    }

    impl<K, V, const N: usize> Iterator for HeaplessLinearMapIntoIter<K, V, N> {
        type Item = (K, V);

        fn next(&mut self) -> Option<Self::Item> {
            self.entries.pop()
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            let len = self.entries.len();
            (len, Some(len))
        }
    }

    impl<K, V, const N: usize> ExactSizeIterator for HeaplessLinearMapIntoIter<K, V, N> {}

    impl<K, V, const N: usize> IntoIterator for HeaplessLinearMap<K, V, N> {
        type Item = (K, V);
        type IntoIter = HeaplessLinearMapIntoIter<K, V, N>;

        /// 要素数を `L` として、作成は `O(L)`、各要素の取得は `O(1)`。
        fn into_iter(mut self) -> Self::IntoIter {
            // 末尾から pop しても iter() と同じ順序になるようにする。
            self.entries.reverse();
            HeaplessLinearMapIntoIter {
                entries: self.entries,
            }
        }
    }

    impl<K, V, const N: usize> Default for HeaplessLinearMap<K, V, N> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<K: fmt::Debug, V: fmt::Debug, const N: usize> fmt::Debug for HeaplessLinearMap<K, V, N> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_map().entries(self.iter()).finish()
        }
    }

    impl<K: Eq, V: PartialEq, const N: usize> PartialEq for HeaplessLinearMap<K, V, N> {
        fn eq(&self, other: &Self) -> bool {
            self.len() == other.len()
                && self
                    .iter()
                    .all(|(key, value)| other.get(key) == Some(value))
        }
    }

    impl<K: Eq, V: Eq, const N: usize> Eq for HeaplessLinearMap<K, V, N> {}

    /// 最大 `N` 個の要素をインラインに保持し、要素を線形探索する集合。
    #[derive(Clone)]
    pub struct HeaplessLinearSet<T, const N: usize> {
        entries: HeaplessLinearMap<T, (), N>,
    }

    /// 最大 2 個の要素を保持する線形探索集合。
    pub type HeaplessLinearSet2<T> = HeaplessLinearSet<T, 2>;
    /// 最大 3 個の要素を保持する線形探索集合。
    pub type HeaplessLinearSet3<T> = HeaplessLinearSet<T, 3>;
    /// 最大 4 個の要素を保持する線形探索集合。
    pub type HeaplessLinearSet4<T> = HeaplessLinearSet<T, 4>;
    /// 最大 5 個の要素を保持する線形探索集合。
    pub type HeaplessLinearSet5<T> = HeaplessLinearSet<T, 5>;

    impl<T, const N: usize> HeaplessLinearSet<T, N> {
        /// 空の集合を作る。`O(1)`。
        pub const fn new() -> Self {
            Self {
                entries: HeaplessLinearMap::new(),
            }
        }

        /// 要素数を返す。`O(1)`。
        pub const fn len(&self) -> usize {
            self.entries.len()
        }

        /// 容量 `N` を返す。`O(1)`。
        pub const fn capacity(&self) -> usize {
            self.entries.capacity()
        }

        /// 要素がなければ `true` を返す。`O(1)`。
        pub const fn is_empty(&self) -> bool {
            self.entries.is_empty()
        }

        /// 要素数が容量に達していれば `true` を返す。`O(1)`。
        pub const fn is_full(&self) -> bool {
            self.entries.is_full()
        }

        /// 挿入順に要素への共有参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
            self.entries.keys()
        }

        /// 挿入順に 0 から数えて `n` 番目の要素への共有参照を返す。範囲外なら `None` を返す。計算量は `O(1)`。
        pub fn nth_entry(&self, n: usize) -> Option<&T> {
            self.entries.nth_entry(n).map(|(value, ())| value)
        }

        /// 全要素を破棄する。要素数を `L` とし、要素ごとの破棄を定数時間とすると `O(L)`。
        pub fn clear(&mut self) {
            self.entries.clear();
        }

        /// 要素を含むなら `true` を返す。
        ///
        /// 要素数を `L` とし、要素の比較を定数時間とすると最悪 `O(L)`。
        pub fn contains<Q: Eq + ?Sized>(&self, value: &Q) -> bool
        where
            T: Borrow<Q>,
        {
            self.entries.contains_key(value)
        }

        /// 要素を追加し、`Ok(true)` を返す。
        ///
        /// すでに含まれる要素なら満杯でも `Ok(false)` を返す。新しい要素で満杯なら要素を `Err` で返す。
        /// 要素数を `L` とし、要素の比較と破棄を定数時間とすると最悪 `O(L)`。
        pub fn insert(&mut self, value: T) -> Result<bool, T>
        where
            T: Eq,
        {
            self.entries
                .insert(value, ())
                .map(|old| old.is_none())
                .map_err(|(value, ())| value)
        }

        /// 要素を削除し、削除できたときに `true` を返す。
        ///
        /// 後続の要素を前に詰め、残った要素の挿入順を保つ。
        /// 要素数を `L` とし、要素の比較と破棄を定数時間とすると最悪 `O(L)`。
        pub fn remove<Q: Eq + ?Sized>(&mut self, value: &Q) -> bool
        where
            T: Borrow<Q>,
        {
            self.entries.remove(value).is_some()
        }
    }

    impl<T, const N: usize> Default for HeaplessLinearSet<T, N> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T: fmt::Debug, const N: usize> fmt::Debug for HeaplessLinearSet<T, N> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_set().entries(self.iter()).finish()
        }
    }

    impl<T: Eq, const N: usize> PartialEq for HeaplessLinearSet<T, N> {
        fn eq(&self, other: &Self) -> bool {
            self.entries == other.entries
        }
    }

    impl<T: Eq, const N: usize> Eq for HeaplessLinearSet<T, N> {}
}

#[cfg(test)]
mod tests {
    use super::mod_heapless::{HeaplessLinearMap, HeaplessLinearSet, HeaplessVec};
    use rand::{Rng, SeedableRng, rngs::SmallRng};
    use std::cell::Cell;
    use std::collections::{BTreeMap, BTreeSet, HashSet};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn zero_capacity() {
        let mut vec = HeaplessVec::<_, 0>::new();
        assert!(vec.is_empty());
        assert!(vec.is_full());
        assert_eq!(vec.capacity(), 0);
        assert_eq!(vec.push(1), Err(1));
        assert_eq!(vec.insert(0, 2), Err(2));
        assert_eq!(vec.pop(), None);
        assert_eq!(vec.as_mut_slice(), &mut []);
        vec.clear();

        let mut map = HeaplessLinearMap::<_, _, 0>::new();
        assert!(map.is_empty());
        assert!(map.is_full());
        assert_eq!(map.insert(1, 2), Err((1, 2)));
        assert_eq!(map.remove(&1), None);

        let mut set = HeaplessLinearSet::<_, 0>::new();
        assert!(set.is_empty());
        assert!(set.is_full());
        assert_eq!(set.insert(1), Err(1));
        assert!(!set.remove(&1));
    }

    #[test]
    fn vec_preserves_order_and_can_reuse_capacity() {
        let mut vec = HeaplessVec::<_, 4>::default();
        assert_eq!(vec.push(2), Ok(()));
        assert_eq!(vec.insert(0, 1), Ok(()));
        assert_eq!(vec.insert(vec.len(), 4), Ok(()));
        assert_eq!(vec.insert(2, 3), Ok(()));
        assert!(vec.is_full());
        assert_eq!(vec.push(5), Err(5));
        assert_eq!(vec.insert(1, 5), Err(5));
        assert_eq!(&vec[..], &[1, 2, 3, 4]);

        assert_eq!(vec.remove(1), 2);
        assert_eq!(&vec[..], &[1, 3, 4]);
        assert_eq!(vec.swap_remove(0), 1);
        assert_eq!(&vec[..], &[4, 3]);
        assert_eq!(vec.push(5), Ok(()));
        assert_eq!(vec.pop(), Some(5));
        for value in &mut vec {
            *value *= 2;
        }
        assert_eq!(vec.as_slice(), &[8, 6]);
        assert_eq!(vec.clone(), vec);
        assert_eq!(format!("{vec:?}"), "[8, 6]");
        assert!(HashSet::from([vec.clone()]).contains(&vec));
        vec.truncate(4);
        assert_eq!(vec.as_slice(), &[8, 6]);
        vec.clear();
        assert!(vec.is_empty());
        assert_eq!(vec.push(9), Ok(()));
        assert_eq!(vec[0], 9);
    }

    #[test]
    fn vec_accepts_zero_sized_elements() {
        let mut vec = HeaplessVec::<_, 3>::new();
        assert_eq!(vec.push(()), Ok(()));
        assert_eq!(vec.insert(0, ()), Ok(()));
        assert_eq!(vec.insert(2, ()), Ok(()));
        assert_eq!(vec.as_slice(), &[(); 3]);
        vec.remove(1);
        assert_eq!(vec.pop(), Some(()));
        vec.truncate(0);
        assert!(vec.is_empty());
    }

    #[test]
    fn vec_drops_each_non_copy_value_even_when_truncation_panics() {
        struct DropProbe<'a> {
            drops: &'a Cell<usize>,
            panic_on_drop: bool,
        }

        impl Drop for DropProbe<'_> {
            fn drop(&mut self) {
                self.drops.set(self.drops.get() + 1);
                assert!(!self.panic_on_drop, "破棄中のパニックを再現");
            }
        }

        let drops = [const { Cell::new(0) }; 5];
        let probe = |i| DropProbe {
            drops: &drops[i],
            panic_on_drop: i == 2,
        };

        let mut vec = HeaplessVec::<_, 4>::new();
        assert!(vec.push(probe(0)).is_ok());
        assert!(vec.push(probe(2)).is_ok());
        assert!(vec.insert(1, probe(1)).is_ok());
        assert!(vec.push(probe(3)).is_ok());
        let removed = vec.remove(1);
        assert_eq!(drops[1].get(), 0);
        drop(removed);

        assert!(catch_unwind(AssertUnwindSafe(|| vec.truncate(1))).is_err());
        assert_eq!(vec.len(), 1);
        assert_eq!(drops.each_ref().map(Cell::get), [0, 1, 1, 1, 0]);
        assert!(vec.push(probe(4)).is_ok());
        drop(vec);
        assert_eq!(drops.each_ref().map(Cell::get), [1; 5]);
    }

    #[test]
    fn map_index_and_iteration() {
        let mut map = HeaplessLinearMap::<String, _, 2>::new();
        map.insert("a".into(), 1).unwrap();
        map.insert("bb".into(), 2).unwrap();
        for value in map.values_mut() {
            *value *= 10;
        }
        for (key, value) in &mut map {
            *value += key.len();
        }
        assert_eq!(map["a"], 11);
        assert_eq!(map["bb"], 22);
        let mut pairs = Vec::new();
        for (key, value) in &map {
            pairs.push((key.clone(), *value));
        }
        assert_eq!(pairs, [("a".into(), 11), ("bb".into(), 22)]);
        assert!(map.into_iter().eq(pairs));
    }

    #[test]
    #[should_panic(expected = "no entry found for key")]
    fn map_index_missing_key() {
        let map = HeaplessLinearMap::<String, usize, 0>::new();
        let _ = map["missing"];
    }

    #[test]
    fn map_into_iter_drops_remaining_values() {
        use std::rc::Rc;

        let value = Rc::new(());
        let mut map = HeaplessLinearMap::<_, _, 2>::new();
        map.insert(0, Rc::clone(&value)).unwrap();
        map.insert(1, Rc::clone(&value)).unwrap();
        let mut iter = map.into_iter();
        let first = iter.next().unwrap();
        assert_eq!(iter.len(), 1);
        drop(iter);
        assert_eq!(Rc::strong_count(&value), 2);
        drop(first);
        assert_eq!(Rc::strong_count(&value), 1);
    }

    #[test]
    fn map_nth_entry_follows_iteration_order() {
        let mut map = HeaplessLinearMap::<_, _, 3>::new();
        assert_eq!(map.nth_entry(0), None);
        map.insert('b', 1).unwrap();
        map.insert('a', 2).unwrap();
        map.insert('c', 3).unwrap();
        map.insert('a', 4).unwrap();
        assert_eq!(map.nth_entry(0), Some((&'b', &1)));
        assert_eq!(map.nth_entry(1), Some((&'a', &4)));
        assert_eq!(map.nth_entry(2), Some((&'c', &3)));
        assert_eq!(map.nth_entry(3), None);

        assert_eq!(map.remove(&'b'), Some(1));
        assert_eq!(map.nth_entry(0), Some((&'a', &4)));
        assert_eq!(map.nth_entry(1), Some((&'c', &3)));
        assert_eq!(map.nth_entry(2), None);
        map.insert('b', 5).unwrap();
        assert!(map.keys().copied().eq(['a', 'c', 'b']));
    }

    #[test]
    fn set_remove_preserves_insertion_order() {
        let mut set = HeaplessLinearSet::<_, 4>::new();
        assert_eq!(set.nth_entry(0), None);
        for value in [3, 1, 4, 2] {
            set.insert(value).unwrap();
        }
        assert_eq!(set.nth_entry(0), Some(&3));
        assert_eq!(set.nth_entry(1), Some(&1));
        assert!(set.remove(&1));
        assert!(set.iter().copied().eq([3, 4, 2]));
        assert_eq!(set.nth_entry(1), Some(&4));
        assert_eq!(set.nth_entry(3), None);
        set.insert(1).unwrap();
        assert_eq!(set.nth_entry(3), Some(&1));
    }

    #[test]
    fn map_updates_existing_keys_at_capacity() {
        let mut map = HeaplessLinearMap::<_, _, 2>::default();
        assert_eq!(map.capacity(), 2);
        assert_eq!(map.insert(String::from("a"), 1), Ok(None));
        assert_eq!(format!("{map:?}"), r#"{"a": 1}"#);
        assert_eq!(map.insert(String::from("b"), 2), Ok(None));
        assert!(map.is_full());
        assert_eq!(map.insert(String::from("a"), 3), Ok(Some(1)));
        assert_eq!(
            map.insert(String::from("c"), 4),
            Err((String::from("c"), 4))
        );
        assert_eq!(map.get("a"), Some(&3));
        *map.get_mut("b").unwrap() = 5;
        for (_, value) in map.iter_mut() {
            *value += 1;
        }
        assert!(map.keys().map(String::as_str).eq(["a", "b"]));
        assert!(map.values().rev().copied().eq([6, 4]));

        let mut reversed = HeaplessLinearMap::new();
        assert_eq!(reversed.insert(String::from("b"), 6), Ok(None));
        assert_eq!(reversed.insert(String::from("a"), 4), Ok(None));
        assert_eq!(map, reversed);
        assert_eq!(map.remove("a"), Some(4));
        assert!(!map.contains_key("a"));
        assert_eq!(map.get("b"), Some(&6));
        assert_eq!(map.insert(String::from("c"), 7), Ok(None));
    }

    #[test]
    fn set_recognizes_duplicates_at_capacity() {
        let mut set = HeaplessLinearSet::<_, 2>::default();
        assert_eq!(set.capacity(), 2);
        assert_eq!(set.insert(String::from("a")), Ok(true));
        assert_eq!(format!("{set:?}"), r#"{"a"}"#);
        assert_eq!(set.insert(String::from("b")), Ok(true));
        assert!(set.is_full());
        assert_eq!(set.insert(String::from("a")), Ok(false));
        assert_eq!(set.insert(String::from("c")), Err(String::from("c")));
        assert!(set.contains("a"));

        let mut reversed = HeaplessLinearSet::new();
        assert_eq!(reversed.insert(String::from("b")), Ok(true));
        assert_eq!(reversed.insert(String::from("a")), Ok(true));
        assert_eq!(set, reversed);
        assert!(set.remove("a"));
        assert!(!set.remove("a"));
        assert!(set.contains("b"));
        assert_eq!(set.insert(String::from("c")), Ok(true));
    }

    #[test]
    fn random_map_operations_match_btree_map() {
        const CAPACITY: usize = 3;
        let mut rng = SmallRng::seed_from_u64(42);
        let mut map = HeaplessLinearMap::<_, _, CAPACITY>::new();
        let mut expected = BTreeMap::new();
        for _ in 0..1_000 {
            let key = rng.random_range(0..5);
            match rng.random_range(0..10) {
                0..=5 => {
                    let value = rng.random_range(0..5);
                    let result = if expected.len() < CAPACITY || expected.contains_key(&key) {
                        Ok(expected.insert(key, value))
                    } else {
                        Err((key, value))
                    };
                    assert_eq!(map.insert(key, value), result, "キー {key}, 値 {value}");
                }
                6 | 7 => assert_eq!(map.remove(&key), expected.remove(&key), "キー {key}"),
                8 => assert_eq!(map.get(&key), expected.get(&key), "キー {key}"),
                _ => {
                    map.clear();
                    expected.clear();
                }
            }
            assert_eq!(map.len(), expected.len());
            assert_eq!(
                map.iter()
                    .map(|(&k, &v)| (k, v))
                    .collect::<BTreeMap<_, _>>(),
                expected
            );
        }
    }

    #[test]
    fn random_set_operations_match_btree_set() {
        const CAPACITY: usize = 3;
        let mut rng = SmallRng::seed_from_u64(43);
        let mut set = HeaplessLinearSet::<_, CAPACITY>::new();
        let mut expected = BTreeSet::new();
        for _ in 0..1_000 {
            let value = rng.random_range(0..5);
            match rng.random_range(0..10) {
                0..=5 => {
                    let result = if expected.len() < CAPACITY || expected.contains(&value) {
                        Ok(expected.insert(value))
                    } else {
                        Err(value)
                    };
                    assert_eq!(set.insert(value), result, "要素 {value}");
                }
                6 | 7 => assert_eq!(set.remove(&value), expected.remove(&value), "要素 {value}"),
                8 => assert_eq!(
                    set.contains(&value),
                    expected.contains(&value),
                    "要素 {value}"
                ),
                _ => {
                    set.clear();
                    expected.clear();
                }
            }
            assert_eq!(set.len(), expected.len());
            assert_eq!(set.iter().copied().collect::<BTreeSet<_>>(), expected);
        }
    }
}
