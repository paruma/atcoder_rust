// 問題文と制約は読みましたか？
// #[fastout]
fn main() {
    input! {
        n: usize,
        f: [Usize1; n],
    }

    let d = Doubling::new(&f, n);

    let f2 = (0..n).map(|i| d.eval(n, i)).collect_vec();

    let ans = f2
        .iter()
        .copied()
        .counts()
        .values()
        .map(|c| c * (c - 1) / 2)
        .sum::<usize>();
    println!("{}", ans);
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
use doubling::*;
#[allow(clippy::module_inception)]
pub mod doubling {
    #[derive(Clone, Debug)]
    pub struct Doubling {
        n: usize,
        log: usize,
        dp: Vec<Vec<usize>>,
    }

    impl Doubling {
        /// doubling 前処理の構築をする。
        ///
        /// # Arguments
        /// * `f` - 各頂点の遷移先
        /// * `k` - 合成回数の最大値 (`k>=1`)
        ///
        /// # 計算量
        /// O(n log k) (n = f.len())
        pub fn new(f: &[usize], k: usize) -> Doubling {
            let n = f.len();
            // k を2進展開したときの桁数
            let log = (usize::BITS - k.leading_zeros()) as usize;
            // dp[i][x] = (f の 2^i 回合成)(x)
            let mut dp = vec![vec![0; n]; log];
            if k >= 1 {
                dp[0] = f.to_vec();
            }
            for i in 1..log {
                for x in 0..n {
                    let fp = &dp[i - 1];
                    dp[i][x] = fp[fp[x]];
                }
            }

            Doubling { n, log, dp }
        }

        /// `(f の k 回合成)(x)` を求める。
        ///
        /// # 計算量
        /// O(log k)
        pub fn eval(&self, k: usize, x: usize) -> usize {
            assert!((0..self.n).contains(&x));
            assert!(k < (1 << self.log));

            if k == 0 {
                return x;
            }
            let k_bits = (usize::BITS - k.leading_zeros()) as usize;

            self.dp
                .iter()
                .enumerate()
                .take(k_bits)
                .filter(|(i, _)| (k >> i) & 1 == 1)
                .map(|(_, fp)| fp)
                .fold(x, |acc, fp| fp[acc])
        }
    }
}
