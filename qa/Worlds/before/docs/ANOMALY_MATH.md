# UNFOUND Expansion 2 — Anomaly Combinatorial Mathematics (`MX-68` .. `MX-71`)

## 1. Base Catalog Size
- `assets/data/anomalies.ron`: **160** 3D leaves (`1..=160`)
- `assets/data/anomalies_exp2.ron`: **216** 3D leaves (`161..=376`)
- `assets/data/anomalies_2d.ron`: **64** 2D leaves
- **Total Base Vocabulary**: `160 + 216 + 64 = 440` leaves.

## 2. `MX-70` Conservative Combination Lower Bound (`> 10^80`)
Even restricting solely to balanced depth-4 ASTs with `K = 16` distinct leaves selected from the `N = 440` leaf vocabulary, `O = 10` structural combinators across `K - 1 = 15` internal nodes, and minimal 8-bit (`Q = 2^8 = 256`) quantized parameter modulation per leaf (`scale`, `phase`, `rate` trimmed conservatively to `8` effective independent bits):

\[
\log_{10}(\Omega) \;\ge\; \log_{10}\binom{440}{16} + 15\log_{10}(10) + 16 \cdot 8 \log_{10}(2)
\]

- \(\log_{10}\binom{440}{16} \approx 28.91\)
- \(15\log_{10}(10) = 15.00\)
- \(16 \cdot 8 \log_{10}(2) \approx 38.53\)
- **Conservative Lower Bound Sum:** \(28.91 + 15.00 + 38.53 = \mathbf{82.44 > 80.0}\) (\(\Omega > 2.7 \times 10^{82} > 10^{80}\)), verified in `gen_anomaly::genome_engine::tests::mx70_above_ten_to_80`.

With full AST shape degeneracy, 3 quantized bytes (`24` bits) per leaf, and 512-bit BLAKE3 DNA seeds, the reachable anomaly space vastly exceeds `10^{130}`.

## 3. Guardrails, Repair-Before-Reject & `MX-71` Novelty
1. **Incompatibility & Budget Repair (`generate_anomaly_tree`)**: Any mutually incompatible leaf pair, over-budget `Intense` anomaly (`> 2`), or Calm-mode comfort violation is swapped deterministically for a compatible sibling leaf or trimmed cleanly—verified across 1,000 random DNAs.
2. **Threshold & Anti-Scare Invariant**: Threshold portals remain strictly unobstructed and `allow_scares = false`.
3. **Novelty (`MX-71`)**: Each decoded tree generates a 64-bit SimHash (`Hamming distance <= 6` near-duplicate check against `Universe::seen_simhashes`), resampling deterministically up to 8 attempts before settling.
