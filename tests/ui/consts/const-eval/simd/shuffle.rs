//@ run-pass

// these tests are copied from `tests/ui/simd/intrinsic/generic-elements-pass.rs`
#![feature(repr_simd, intrinsics, core_intrinsics)]

#[path = "../../../../auxiliary/minisimd.rs"]
mod minisimd;
use std::intrinsics::simd::simd_shuffle;

use minisimd::*;

#[repr(simd)]
struct SimdShuffleIdx<const LEN: usize>([u32; LEN]);

macro_rules! all_eq {
    ($a: expr, $b: expr) => {{
        let a = $a;
        let b = $b;
        // type inference works better with the concrete type on the
        // left, but humans work better with the expected on the
        // right.
        assert!(b == a, "{:?} != {:?}", a, b);
    }};
}

macro_rules! simd_shuffle {
    ($a: expr, $b: expr, $shuffle: expr) => {
        const { simd_shuffle($a, $b, const { SimdShuffleIdx($shuffle) } ) }
    };
}

fn main() {
    const X2: i32x2 = i32x2::from_array([20, 21]);
    const X4: i32x4 = i32x4::from_array([40, 41, 42, 43]);
    const X8: i32x8 = i32x8::from_array([80, 81, 82, 83, 84, 85, 86, 87]);

    const Y2: i32x2 = i32x2::from_array([120, 121]);
    const Y4: i32x4 = i32x4::from_array([140, 141, 142, 143]);
    const Y8: i32x8 = i32x8::from_array([180, 181, 182, 183, 184, 185, 186, 187]);
    unsafe {
        all_eq!(simd_shuffle!(X2, Y2, [3, 0]), i32x2::from_array([121, 20]));
        all_eq!(simd_shuffle!(X2, Y2, [3, 0, 1, 2]), i32x4::from_array([121, 20, 21, 120]));
        all_eq!(
            simd_shuffle!(X2, Y2, [3, 0, 1, 2, 1, 2, 3, 0]),
            i32x8::from_array([121, 20, 21, 120, 21, 120, 121, 20])
        );

        all_eq!(simd_shuffle!(X4, Y4, [7, 2]), i32x2::from_array([143, 42]));
        all_eq!(simd_shuffle!(X4, Y4, [7, 2, 5, 0]), i32x4::from_array([143, 42, 141, 40]));
        all_eq!(
            simd_shuffle!(X4, Y4, [7, 2, 5, 0, 3, 6, 4, 1]),
            i32x8::from_array([143, 42, 141, 40, 43, 142, 140, 41])
        );

        all_eq!(simd_shuffle!(X8, Y8, [11, 5]), i32x2::from_array([183, 85]));
        all_eq!(simd_shuffle!(X8, Y8, [11, 5, 15, 0]), i32x4::from_array([183, 85, 187, 80]));
        all_eq!(
            simd_shuffle!(X8, Y8, [11, 5, 15, 0, 3, 8, 12, 1]),
            i32x8::from_array([183, 85, 187, 80, 83, 180, 184, 81])
        );
    }
}
