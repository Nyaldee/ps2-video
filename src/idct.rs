//! Transformée en cosinus inverse 8×8, en entiers : lignes puis colonnes,
//! coefficients cos(kπ/16)·√2·2¹⁴. C'est le même calcul que l'IDCT
//! « simple » de FFmpeg (`-idct simple`), au bit près : les tests comparent
//! les images décodées octet par octet.

use std::num::Wrapping;

const W1: Wrapping<i32> = Wrapping(22725);
const W2: Wrapping<i32> = Wrapping(21407);
const W3: Wrapping<i32> = Wrapping(19266);
const W4: Wrapping<i32> = Wrapping(16383);
const W5: Wrapping<i32> = Wrapping(12873);
const W6: Wrapping<i32> = Wrapping(8867);
const W7: Wrapping<i32> = Wrapping(4520);
/// L'arrondi et le décalage des lignes, puis des colonnes (l'arrondi y est un
/// multiple de W4, comme dans FFmpeg).
const ROW_ROUND: i32 = 1 << (ROW_SHIFT - 1);
const ROW_SHIFT: i32 = 11;
const COL_ROUND: i32 = (1 << (COL_SHIFT - 1)) / W4.0 * W4.0;
const COL_SHIFT: i32 = 20;

/// Le bloc (ordre naturel, ligne par ligne) est transformé sur place.
pub fn idct(block: &mut [i32; 64]) {
    for row in block.as_chunks_mut::<8>().0 {
        if row[1..].iter().all(|&c| c == 0) {
            // Ligne réduite au continu : un simple décalage, comme FFmpeg
            // (le calcul complet arrondirait un peu différemment).
            let dc = (row[0] << 3) as i16 as i32;
            row.fill(dc);
        } else {
            *row = transform(*row, ROW_ROUND).map(|v| v >> ROW_SHIFT);
        }
    }
    for x in 0..8 {
        let col: [i32; 8] = std::array::from_fn(|y| block[y * 8 + x]);
        let out = if col[1..].iter().all(|&v| v == 0) {
            // Colonne réduite au continu : le calcul complet donne la même
            // valeur partout.
            [(W4 * Wrapping(col[0]) + Wrapping(COL_ROUND)).0; 8]
        } else {
            transform(col, COL_ROUND)
        };
        for (y, v) in out.into_iter().enumerate() {
            block[y * 8 + x] = v >> COL_SHIFT;
        }
    }
}

/// Une ligne ou une colonne, avant décalage. Un flux abîmé peut dépasser
/// 32 bits : le calcul boucle, comme celui de FFmpeg.
#[inline]
fn transform(c: [i32; 8], round: i32) -> [i32; 8] {
    let c = c.map(Wrapping);
    let (mid, quarter) = (W4 * c[0] + Wrapping(round), W4 * c[4]);
    let a0 = mid + quarter + W2 * c[2] + W6 * c[6];
    let a1 = mid - quarter + W6 * c[2] - W2 * c[6];
    let a2 = mid - quarter - W6 * c[2] + W2 * c[6];
    let a3 = mid + quarter - W2 * c[2] - W6 * c[6];
    let b0 = W1 * c[1] + W3 * c[3] + W5 * c[5] + W7 * c[7];
    let b1 = W3 * c[1] - W7 * c[3] - W1 * c[5] - W5 * c[7];
    let b2 = W5 * c[1] - W1 * c[3] + W7 * c[5] + W3 * c[7];
    let b3 = W7 * c[1] - W5 * c[3] + W3 * c[5] - W1 * c[7];
    [a0 + b0, a1 + b1, a2 + b2, a3 + b3, a3 - b3, a2 - b2, a1 - b1, a0 - b0].map(|v| v.0)
}

#[cfg(test)]
mod tests {
    use super::idct;

    #[test]
    fn dc_only_is_flat() {
        let mut b = [0; 64];
        b[0] = 8 * 100;
        idct(&mut b);
        assert!(b.iter().all(|&v| v == 100));
    }
}
