// #[fastout]
fn main() {
    input! {
        nv: usize,
        ne: usize,
        es: [(Usize1, Usize1, i64); ne],
    }

    let adj = es
        .iter()
        .copied()
        .fold(vec![vec![]; nv], |mut acc, (from, to, c)| {
            acc[from].push((to, c));
            acc
        });

    let mut open: Queue<(usize, i64, i64)> = Queue::new();
    let mut visited: Vec<HeaplessLinearSet<i64, 2>> = vec![HeaplessLinearSet::new(); nv];
    let mut dist = vec![None; nv];

    open.push((0, 0, -1));

    while let Some((cur_v, cur_d, prev_color)) = open.pop() {
        if visited[cur_v].is_full() || visited[cur_v].contains(&prev_color) {
            continue;
        }
        visited[cur_v].insert(prev_color).unwrap();
        if dist[cur_v].is_none() {
            dist[cur_v] = Some(cur_d);
        }

        for &(next_v, next_color) in &adj[cur_v] {
            if next_color != prev_color {
                open.push((next_v, cur_d + 1, next_color));
            }
        }
    }
    let ans = dist[nv - 1];
    if let Some(ans) = ans {
        println!("{}", ans);
    } else {
        println!("-1");
    }
}

#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use super::*;
    #[allow(unused_imports)]
    use rand::{rngs::SmallRng, seq::SliceRandom, *};

    #[test]
    fn test_problem() {
        assert_eq!(1 + 1, 2);
    }

    /// 間違っていたら false を返す
    fn process_one_test(rng: &mut SmallRng) -> bool {
        // ==== 問題を作る ====
        let n = rng.random_range(1..=10);
        let xs = (0..n).map(|_| rng.random_range(0..10)).collect_vec();

        // ==== 解く ====
        let main_ans = xs.len();
        let naive_ans = 1;

        // ==== 間違っていたら報告をする ====
        if main_ans != naive_ans {
            // 問題を出力
            println!("{:?}", (n, xs));
            println!("main ans : {:?}", main_ans);
            println!("naive ans: {:?}", naive_ans);
            return false;
        }
        true
    }

    #[allow(unreachable_code)]
    #[test]
    #[ignore]
    fn test_with_naive() {
        let num_tests = 100;
        let max_wrong_case = 10; // この件数間違いが見つかったら打ち切り
        let mut cnt_wrong = 0;
        let mut rng = SmallRng::seed_from_u64(42);
        // let mut rng = SmallRng::from_os_rng();
        for _ in 0..num_tests {
            let is_ok = process_one_test(&mut rng);
            if !is_ok {
                cnt_wrong += 1;
            }
            if cnt_wrong >= max_wrong_case {
                break;
            }
        }
        if cnt_wrong > 0 {
            println!("{} cases are wrong.", cnt_wrong);
            panic!();
        }
    }
}

// ====== import ======
#[allow(unused_imports)]
use {
    itertools::{Itertools, chain, iproduct, izip},
    proconio::{
        derive_readable, fastout, input,
        marker::{Bytes, Chars, Usize1},
    },
    rand::{Rng, SeedableRng, rngs::SmallRng, seq::SliceRandom},
    std::{
        cmp::Reverse,
        collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet},
    },
};

// ====== output func ======
#[allow(unused_imports)]
use print_util::*;
pub mod print_util {
    use itertools::Itertools;
    use proconio::fastout;

    #[fastout]
    pub fn print_vec<T: std::fmt::Display>(arr: &[T]) {
        for a in arr {
            println!("{}", a);
        }
    }

    #[fastout]
    pub fn print_vec_1line<T: std::fmt::Display>(arr: &[T]) {
        println!("{}", arr.iter().join(" "));
    }

    #[fastout]
    pub fn print_vec2<T: std::fmt::Display, R: AsRef<[T]>>(arr: &[R]) {
        for row in arr {
            println!("{}", row.as_ref().iter().join(" "));
        }
    }

    pub fn print_bytes(bytes: &[u8]) {
        println!("{}", std::str::from_utf8(bytes).unwrap());
    }

    pub fn print_chars(chars: &[char]) {
        println!("{}", chars.iter().collect::<String>());
    }

    #[fastout]
    pub fn print_vec_bytes<R: AsRef<[u8]>>(vec_bytes: &[R]) {
        for row in vec_bytes {
            println!("{}", std::str::from_utf8(row.as_ref()).unwrap());
        }
    }

    #[fastout]
    pub fn print_vec_chars<R: AsRef<[char]>>(vec_chars: &[R]) {
        for row in vec_chars {
            println!("{}", row.as_ref().iter().collect::<String>());
        }
    }

    pub fn print_yesno(ans: bool) {
        println!("{}", if ans { "Yes" } else { "No" });
    }
}

// ====== snippet ======
// 使用したテンプレート・スニペットの公開元:
// https://github.com/paruma/atcoder_rust
use mod_queue::*;
pub mod mod_queue {
    use std::collections::VecDeque;

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Queue<T> {
        raw: VecDeque<T>,
    }

    impl<T> Queue<T> {
        pub fn new() -> Self {
            Queue {
                raw: VecDeque::new(),
            }
        }
        pub fn push(&mut self, value: T) {
            self.raw.push_back(value)
        }

        pub fn pop(&mut self) -> Option<T> {
            self.raw.pop_front()
        }

        pub fn peek(&self) -> Option<&T> {
            self.raw.front()
        }

        pub fn is_empty(&self) -> bool {
            self.raw.is_empty()
        }

        pub fn len(&self) -> usize {
            self.raw.len()
        }
    }

    impl<T> Default for Queue<T> {
        fn default() -> Self {
            Self::new()
        }
    }
}

use mod_heapless::*;
pub mod mod_heapless {
    use std::borrow::Borrow;
    use std::fmt;
    use std::hash::{Hash, Hasher};
    use std::mem::{self, MaybeUninit};
    use std::ops::{Deref, DerefMut};
    use std::{ptr, slice};

    /// 最大 `N` 個の要素をインラインに保持する可変長配列。
    pub struct HeaplessVec<T, const N: usize> {
        // buf[..len] のみが初期化済みの T を所有する。
        buf: [MaybeUninit<T>; N],
        len: usize,
    }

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

        /// キーと値への共有参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> + ExactSizeIterator {
            self.entries.iter().map(|(key, value)| (key, value))
        }

        /// キーへの共有参照と値への可変参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn iter_mut(
            &mut self,
        ) -> impl DoubleEndedIterator<Item = (&K, &mut V)> + ExactSizeIterator {
            self.entries.iter_mut().map(|(key, value)| (&*key, value))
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
        /// 空いた位置を末尾の要素で埋めるため、反復順序が変わることがある。
        /// 要素数を `L` とし、キーの比較と破棄を定数時間とすると最悪 `O(L)`。
        pub fn remove<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
        where
            K: Borrow<Q>,
        {
            let index = self.position(key)?;
            let (_, value) = self.entries.swap_remove(index);
            Some(value)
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

        /// 要素への共有参照を返すイテレータを作る。作成と各要素の取得は `O(1)`。
        pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator {
            self.entries.iter().map(|(value, ())| value)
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
        /// 空いた位置を末尾の要素で埋めるため、反復順序が変わることがある。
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
