impl Solution {
    pub fn split_array(nums: Vec<i32>, k: i32) -> i32 {
        let mut lo = *nums.iter().max().unwrap() as i64;
        let mut hi: i64 = nums.iter().map(|&x| x as i64).sum();

        while lo < hi {
            let mid = lo.midpoint(hi);
            if Self::can_split(&nums, k, mid) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }

        lo as i32
    }

    fn can_split(nums: &[i32], k: i32, limit: i64) -> bool {
        let mut parts = 1;
        let mut cur = 0i64;
        for &x in nums {
            if cur + x as i64 > limit {
                parts += 1;
                cur = x as i64;
            } else {
                cur += x as i64;
            }
        }
        parts <= k
    }
}
