# Domain H write-all — cell map (RM-9001..10000 + WS18/19/20)

Branch `mega/w-h` off `origin/main` (84f89c2, ledger
2,917/10,000). **WRITE-ONLY** under the user's order:
no CI until all 10,000 are written, `[skip ci]` commits,
no local builds/tests, no main edits, no ledger/count
movement. Everything below is **WRITTEN, unwired,
unverified, uncounted**.

Read first: `security-cells.md`, `plugin-cells.md`,
`product-cells.md`, `trust-cells.md`, `g-gh-cells.md`
(plus e-gh/f-gh evidence) and roadmap 18/19/20. Those
slices claimed scattered H cells and most WS items as
model/docs/partial. This replacement slice writes the
remaining domain-H surface as evaluable pure logic so
the fix phase has code for every cell, and classifies
each cell by what its proof still needs instead of
faking completion. Overlap with prior claims is for
the integrator to adjudicate before counting.

## Files (new only)

| File | Covers |
| --- | --- |
| `crates/rm-core/src/write_h_catalog.rs` | All 1,000 H cells + 150 WS items enumerated, classified, tallied |
| `crates/rm-core/src/write_h_security.rs` | H01/H02 + WS18: threat register, boundaries, approvals, SBOM generation/audit, provenance, disclosure, untrusted-project acceptance |
| `crates/rm-core/src/write_h_release.rs` | H03/H13: channels/promotion, release gate, rollback, compat matrix generation, deprecation, update manifest |
| `crates/rm-core/src/write_h_docs.rs` | H04/H05 + WS20 docs: coverage/link/example checks, offline bundle, template gallery, tutorials EN/BN parity, showcase honesty |
| `crates/rm-core/src/write_h_ecosystem.rs` | H08/H09/H14: partner matrix, contribution guides, executable roadmap, moderation, migration fidelity, skill evals |
| `crates/rm-core/src/write_h_support.rs` | H10/H18: support bundle, doctor model, SLA/escalation, incident lifecycle, postmortem, drills |
| `crates/rm-core/src/write_h_business.rs` | H11/H12/H19/H20: license matrix, benchmark claims, adoption metrics, research portfolio |
| `crates/rm-core/src/write_h_access.rs` | H15/H16/H17: exercises/rubric grading, a11y/localization audit, subtitle checks, privacy flows/PIA |
| `crates/rm-plugin/src/write_h_sdk.rs` | H06 + WS19: extension catalog, example registry, conformance runner model, scaffold, acceptance plugin, API deprecation |
| `crates/rm-plugin/src/write_h_marketplace.rs` | H07 + WS19: listing gate, offline index search, moderation queue, revocation monotonicity, update planning, telemetry allowlist/k-anonymity |
| `docs/mega/w-h-cells.md` | This map |
| `docs/mega/w-h-threat-model.md` | Written threat model + boundary inventory (RM-1873/1894) |
| `docs/mega/w-h-disclosure-runbook.md` | Disclosure + incident/support runbook (RM-1888/1895, H10/H18 D50 seed) |
| `docs/mega/w-h-wiring.md` | Integrator wiring + honest blocked list |

## Written count

- Domain H cells written: **1,000 / 1,000** (RM-9001..10000)
  - model-written: 740 (37 dimensions x 20 workstreams)
  - gate-written, needs CI/runtime/hardware proof: 100
    (D12/D22/D23/D25/D48 x 20)
  - contract-written, needs surface wiring: 120
    (D06/D29/D30/D31/D32/D42 x 20)
  - policy-written, needs human/hosting/spending: 40
    (D37/D50 x 20)
- WS18/19/20 items written: **150 / 150** (RM-1851..2000,
  titles enumerated in `write_h_catalog::WS_TITLES`)
- **Total written entries: 1,150. Counted: 0.**

## Cells by workstream

Cell = base + dimension - 1. Dimension states are
uniform by design (see `dimension_state`); the module
column is where that workstream's written logic lives.

### H01 Security architecture (RM-9001..9050) — `write_h_security`

- model-written (37): RM-9001, RM-9002, RM-9003, RM-9004, RM-9005, RM-9007, RM-9008, RM-9009, RM-9010, RM-9011, RM-9013, RM-9014, RM-9015, RM-9016, RM-9017, RM-9018, RM-9019, RM-9020, RM-9021, RM-9024, RM-9026, RM-9027, RM-9028, RM-9033, RM-9034, RM-9035, RM-9036, RM-9038, RM-9039, RM-9040, RM-9041, RM-9043, RM-9044, RM-9045, RM-9046, RM-9047, RM-9049
- gate-needs-proof (5): RM-9012, RM-9022, RM-9023, RM-9025, RM-9048
- contract-needs-surface (6): RM-9006, RM-9029, RM-9030, RM-9031, RM-9032, RM-9042
- policy-needs-human (2): RM-9037, RM-9050

### H02 Supply chain (RM-9051..9100) — `write_h_security`

- model-written (37): RM-9051, RM-9052, RM-9053, RM-9054, RM-9055, RM-9057, RM-9058, RM-9059, RM-9060, RM-9061, RM-9063, RM-9064, RM-9065, RM-9066, RM-9067, RM-9068, RM-9069, RM-9070, RM-9071, RM-9074, RM-9076, RM-9077, RM-9078, RM-9083, RM-9084, RM-9085, RM-9086, RM-9088, RM-9089, RM-9090, RM-9091, RM-9093, RM-9094, RM-9095, RM-9096, RM-9097, RM-9099
- gate-needs-proof (5): RM-9062, RM-9072, RM-9073, RM-9075, RM-9098
- contract-needs-surface (6): RM-9056, RM-9079, RM-9080, RM-9081, RM-9082, RM-9092
- policy-needs-human (2): RM-9087, RM-9100

### H03 Release engineering (RM-9101..9150) — `write_h_release`

- model-written (37): RM-9101, RM-9102, RM-9103, RM-9104, RM-9105, RM-9107, RM-9108, RM-9109, RM-9110, RM-9111, RM-9113, RM-9114, RM-9115, RM-9116, RM-9117, RM-9118, RM-9119, RM-9120, RM-9121, RM-9124, RM-9126, RM-9127, RM-9128, RM-9133, RM-9134, RM-9135, RM-9136, RM-9138, RM-9139, RM-9140, RM-9141, RM-9143, RM-9144, RM-9145, RM-9146, RM-9147, RM-9149
- gate-needs-proof (5): RM-9112, RM-9122, RM-9123, RM-9125, RM-9148
- contract-needs-surface (6): RM-9106, RM-9129, RM-9130, RM-9131, RM-9132, RM-9142
- policy-needs-human (2): RM-9137, RM-9150

### H04 Documentation (RM-9151..9200) — `write_h_docs`

- model-written (37): RM-9151, RM-9152, RM-9153, RM-9154, RM-9155, RM-9157, RM-9158, RM-9159, RM-9160, RM-9161, RM-9163, RM-9164, RM-9165, RM-9166, RM-9167, RM-9168, RM-9169, RM-9170, RM-9171, RM-9174, RM-9176, RM-9177, RM-9178, RM-9183, RM-9184, RM-9185, RM-9186, RM-9188, RM-9189, RM-9190, RM-9191, RM-9193, RM-9194, RM-9195, RM-9196, RM-9197, RM-9199
- gate-needs-proof (5): RM-9162, RM-9172, RM-9173, RM-9175, RM-9198
- contract-needs-surface (6): RM-9156, RM-9179, RM-9180, RM-9181, RM-9182, RM-9192
- policy-needs-human (2): RM-9187, RM-9200

### H05 Templates and examples (RM-9201..9250) — `write_h_docs`

- model-written (37): RM-9201, RM-9202, RM-9203, RM-9204, RM-9205, RM-9207, RM-9208, RM-9209, RM-9210, RM-9211, RM-9213, RM-9214, RM-9215, RM-9216, RM-9217, RM-9218, RM-9219, RM-9220, RM-9221, RM-9224, RM-9226, RM-9227, RM-9228, RM-9233, RM-9234, RM-9235, RM-9236, RM-9238, RM-9239, RM-9240, RM-9241, RM-9243, RM-9244, RM-9245, RM-9246, RM-9247, RM-9249
- gate-needs-proof (5): RM-9212, RM-9222, RM-9223, RM-9225, RM-9248
- contract-needs-surface (6): RM-9206, RM-9229, RM-9230, RM-9231, RM-9232, RM-9242
- policy-needs-human (2): RM-9237, RM-9250

### H06 Plugin SDK (RM-9251..9300) — `rm-plugin::write_h_sdk`

- model-written (37): RM-9251, RM-9252, RM-9253, RM-9254, RM-9255, RM-9257, RM-9258, RM-9259, RM-9260, RM-9261, RM-9263, RM-9264, RM-9265, RM-9266, RM-9267, RM-9268, RM-9269, RM-9270, RM-9271, RM-9274, RM-9276, RM-9277, RM-9278, RM-9283, RM-9284, RM-9285, RM-9286, RM-9288, RM-9289, RM-9290, RM-9291, RM-9293, RM-9294, RM-9295, RM-9296, RM-9297, RM-9299
- gate-needs-proof (5): RM-9262, RM-9272, RM-9273, RM-9275, RM-9298
- contract-needs-surface (6): RM-9256, RM-9279, RM-9280, RM-9281, RM-9282, RM-9292
- policy-needs-human (2): RM-9287, RM-9300

### H07 Marketplace (RM-9301..9350) — `rm-plugin::write_h_marketplace`

- model-written (37): RM-9301, RM-9302, RM-9303, RM-9304, RM-9305, RM-9307, RM-9308, RM-9309, RM-9310, RM-9311, RM-9313, RM-9314, RM-9315, RM-9316, RM-9317, RM-9318, RM-9319, RM-9320, RM-9321, RM-9324, RM-9326, RM-9327, RM-9328, RM-9333, RM-9334, RM-9335, RM-9336, RM-9338, RM-9339, RM-9340, RM-9341, RM-9343, RM-9344, RM-9345, RM-9346, RM-9347, RM-9349
- gate-needs-proof (5): RM-9312, RM-9322, RM-9323, RM-9325, RM-9348
- contract-needs-surface (6): RM-9306, RM-9329, RM-9330, RM-9331, RM-9332, RM-9342
- policy-needs-human (2): RM-9337, RM-9350

### H08 Partner integrations (RM-9351..9400) — `write_h_ecosystem`

- model-written (37): RM-9351, RM-9352, RM-9353, RM-9354, RM-9355, RM-9357, RM-9358, RM-9359, RM-9360, RM-9361, RM-9363, RM-9364, RM-9365, RM-9366, RM-9367, RM-9368, RM-9369, RM-9370, RM-9371, RM-9374, RM-9376, RM-9377, RM-9378, RM-9383, RM-9384, RM-9385, RM-9386, RM-9388, RM-9389, RM-9390, RM-9391, RM-9393, RM-9394, RM-9395, RM-9396, RM-9397, RM-9399
- gate-needs-proof (5): RM-9362, RM-9372, RM-9373, RM-9375, RM-9398
- contract-needs-surface (6): RM-9356, RM-9379, RM-9380, RM-9381, RM-9382, RM-9392
- policy-needs-human (2): RM-9387, RM-9400

### H09 Community and governance (RM-9401..9450) — `write_h_ecosystem`

- model-written (37): RM-9401, RM-9402, RM-9403, RM-9404, RM-9405, RM-9407, RM-9408, RM-9409, RM-9410, RM-9411, RM-9413, RM-9414, RM-9415, RM-9416, RM-9417, RM-9418, RM-9419, RM-9420, RM-9421, RM-9424, RM-9426, RM-9427, RM-9428, RM-9433, RM-9434, RM-9435, RM-9436, RM-9438, RM-9439, RM-9440, RM-9441, RM-9443, RM-9444, RM-9445, RM-9446, RM-9447, RM-9449
- gate-needs-proof (5): RM-9412, RM-9422, RM-9423, RM-9425, RM-9448
- contract-needs-surface (6): RM-9406, RM-9429, RM-9430, RM-9431, RM-9432, RM-9442
- policy-needs-human (2): RM-9437, RM-9450

### H10 Support and operations (RM-9451..9500) — `write_h_support`

- model-written (37): RM-9451, RM-9452, RM-9453, RM-9454, RM-9455, RM-9457, RM-9458, RM-9459, RM-9460, RM-9461, RM-9463, RM-9464, RM-9465, RM-9466, RM-9467, RM-9468, RM-9469, RM-9470, RM-9471, RM-9474, RM-9476, RM-9477, RM-9478, RM-9483, RM-9484, RM-9485, RM-9486, RM-9488, RM-9489, RM-9490, RM-9491, RM-9493, RM-9494, RM-9495, RM-9496, RM-9497, RM-9499
- gate-needs-proof (5): RM-9462, RM-9472, RM-9473, RM-9475, RM-9498
- contract-needs-surface (6): RM-9456, RM-9479, RM-9480, RM-9481, RM-9482, RM-9492
- policy-needs-human (2): RM-9487, RM-9500

### H11 Licensing and business model (RM-9501..9550) — `write_h_business`

- model-written (37): RM-9501, RM-9502, RM-9503, RM-9504, RM-9505, RM-9507, RM-9508, RM-9509, RM-9510, RM-9511, RM-9513, RM-9514, RM-9515, RM-9516, RM-9517, RM-9518, RM-9519, RM-9520, RM-9521, RM-9524, RM-9526, RM-9527, RM-9528, RM-9533, RM-9534, RM-9535, RM-9536, RM-9538, RM-9539, RM-9540, RM-9541, RM-9543, RM-9544, RM-9545, RM-9546, RM-9547, RM-9549
- gate-needs-proof (5): RM-9512, RM-9522, RM-9523, RM-9525, RM-9548
- contract-needs-surface (6): RM-9506, RM-9529, RM-9530, RM-9531, RM-9532, RM-9542
- policy-needs-human (2): RM-9537, RM-9550

### H12 Benchmarking and showcases (RM-9551..9600) — `write_h_business`

- model-written (37): RM-9551, RM-9552, RM-9553, RM-9554, RM-9555, RM-9557, RM-9558, RM-9559, RM-9560, RM-9561, RM-9563, RM-9564, RM-9565, RM-9566, RM-9567, RM-9568, RM-9569, RM-9570, RM-9571, RM-9574, RM-9576, RM-9577, RM-9578, RM-9583, RM-9584, RM-9585, RM-9586, RM-9588, RM-9589, RM-9590, RM-9591, RM-9593, RM-9594, RM-9595, RM-9596, RM-9597, RM-9599
- gate-needs-proof (5): RM-9562, RM-9572, RM-9573, RM-9575, RM-9598
- contract-needs-surface (6): RM-9556, RM-9579, RM-9580, RM-9581, RM-9582, RM-9592
- policy-needs-human (2): RM-9587, RM-9600

### H13 Compatibility matrix (RM-9601..9650) — `write_h_release`

- model-written (37): RM-9601, RM-9602, RM-9603, RM-9604, RM-9605, RM-9607, RM-9608, RM-9609, RM-9610, RM-9611, RM-9613, RM-9614, RM-9615, RM-9616, RM-9617, RM-9618, RM-9619, RM-9620, RM-9621, RM-9624, RM-9626, RM-9627, RM-9628, RM-9633, RM-9634, RM-9635, RM-9636, RM-9638, RM-9639, RM-9640, RM-9641, RM-9643, RM-9644, RM-9645, RM-9646, RM-9647, RM-9649
- gate-needs-proof (5): RM-9612, RM-9622, RM-9623, RM-9625, RM-9648
- contract-needs-surface (6): RM-9606, RM-9629, RM-9630, RM-9631, RM-9632, RM-9642
- policy-needs-human (2): RM-9637, RM-9650

### H14 Migration services (RM-9651..9700) — `write_h_ecosystem`

- model-written (37): RM-9651, RM-9652, RM-9653, RM-9654, RM-9655, RM-9657, RM-9658, RM-9659, RM-9660, RM-9661, RM-9663, RM-9664, RM-9665, RM-9666, RM-9667, RM-9668, RM-9669, RM-9670, RM-9671, RM-9674, RM-9676, RM-9677, RM-9678, RM-9683, RM-9684, RM-9685, RM-9686, RM-9688, RM-9689, RM-9690, RM-9691, RM-9693, RM-9694, RM-9695, RM-9696, RM-9697, RM-9699
- gate-needs-proof (5): RM-9662, RM-9672, RM-9673, RM-9675, RM-9698
- contract-needs-surface (6): RM-9656, RM-9679, RM-9680, RM-9681, RM-9682, RM-9692
- policy-needs-human (2): RM-9687, RM-9700

### H15 Training and certification (RM-9701..9750) — `write_h_access`

- model-written (37): RM-9701, RM-9702, RM-9703, RM-9704, RM-9705, RM-9707, RM-9708, RM-9709, RM-9710, RM-9711, RM-9713, RM-9714, RM-9715, RM-9716, RM-9717, RM-9718, RM-9719, RM-9720, RM-9721, RM-9724, RM-9726, RM-9727, RM-9728, RM-9733, RM-9734, RM-9735, RM-9736, RM-9738, RM-9739, RM-9740, RM-9741, RM-9743, RM-9744, RM-9745, RM-9746, RM-9747, RM-9749
- gate-needs-proof (5): RM-9712, RM-9722, RM-9723, RM-9725, RM-9748
- contract-needs-surface (6): RM-9706, RM-9729, RM-9730, RM-9731, RM-9732, RM-9742
- policy-needs-human (2): RM-9737, RM-9750

### H16 Accessibility and localization (RM-9751..9800) — `write_h_access`

- model-written (37): RM-9751, RM-9752, RM-9753, RM-9754, RM-9755, RM-9757, RM-9758, RM-9759, RM-9760, RM-9761, RM-9763, RM-9764, RM-9765, RM-9766, RM-9767, RM-9768, RM-9769, RM-9770, RM-9771, RM-9774, RM-9776, RM-9777, RM-9778, RM-9783, RM-9784, RM-9785, RM-9786, RM-9788, RM-9789, RM-9790, RM-9791, RM-9793, RM-9794, RM-9795, RM-9796, RM-9797, RM-9799
- gate-needs-proof (5): RM-9762, RM-9772, RM-9773, RM-9775, RM-9798
- contract-needs-surface (6): RM-9756, RM-9779, RM-9780, RM-9781, RM-9782, RM-9792
- policy-needs-human (2): RM-9787, RM-9800

### H17 Data privacy (RM-9801..9850) — `write_h_access`

- model-written (37): RM-9801, RM-9802, RM-9803, RM-9804, RM-9805, RM-9807, RM-9808, RM-9809, RM-9810, RM-9811, RM-9813, RM-9814, RM-9815, RM-9816, RM-9817, RM-9818, RM-9819, RM-9820, RM-9821, RM-9824, RM-9826, RM-9827, RM-9828, RM-9833, RM-9834, RM-9835, RM-9836, RM-9838, RM-9839, RM-9840, RM-9841, RM-9843, RM-9844, RM-9845, RM-9846, RM-9847, RM-9849
- gate-needs-proof (5): RM-9812, RM-9822, RM-9823, RM-9825, RM-9848
- contract-needs-surface (6): RM-9806, RM-9829, RM-9830, RM-9831, RM-9832, RM-9842
- policy-needs-human (2): RM-9837, RM-9850

### H18 Incident response (RM-9851..9900) — `write_h_support`

- model-written (37): RM-9851, RM-9852, RM-9853, RM-9854, RM-9855, RM-9857, RM-9858, RM-9859, RM-9860, RM-9861, RM-9863, RM-9864, RM-9865, RM-9866, RM-9867, RM-9868, RM-9869, RM-9870, RM-9871, RM-9874, RM-9876, RM-9877, RM-9878, RM-9883, RM-9884, RM-9885, RM-9886, RM-9888, RM-9889, RM-9890, RM-9891, RM-9893, RM-9894, RM-9895, RM-9896, RM-9897, RM-9899
- gate-needs-proof (5): RM-9862, RM-9872, RM-9873, RM-9875, RM-9898
- contract-needs-surface (6): RM-9856, RM-9879, RM-9880, RM-9881, RM-9882, RM-9892
- policy-needs-human (2): RM-9887, RM-9900

### H19 Adoption metrics (RM-9901..9950) — `write_h_business`

- model-written (37): RM-9901, RM-9902, RM-9903, RM-9904, RM-9905, RM-9907, RM-9908, RM-9909, RM-9910, RM-9911, RM-9913, RM-9914, RM-9915, RM-9916, RM-9917, RM-9918, RM-9919, RM-9920, RM-9921, RM-9924, RM-9926, RM-9927, RM-9928, RM-9933, RM-9934, RM-9935, RM-9936, RM-9938, RM-9939, RM-9940, RM-9941, RM-9943, RM-9944, RM-9945, RM-9946, RM-9947, RM-9949
- gate-needs-proof (5): RM-9912, RM-9922, RM-9923, RM-9925, RM-9948
- contract-needs-surface (6): RM-9906, RM-9929, RM-9930, RM-9931, RM-9932, RM-9942
- policy-needs-human (2): RM-9937, RM-9950

### H20 Long-horizon research (RM-9951..10000) — `write_h_business`

- model-written (37): RM-9951, RM-9952, RM-9953, RM-9954, RM-9955, RM-9957, RM-9958, RM-9959, RM-9960, RM-9961, RM-9963, RM-9964, RM-9965, RM-9966, RM-9967, RM-9968, RM-9969, RM-9970, RM-9971, RM-9974, RM-9976, RM-9977, RM-9978, RM-9983, RM-9984, RM-9985, RM-9986, RM-9988, RM-9989, RM-9990, RM-9991, RM-9993, RM-9994, RM-9995, RM-9996, RM-9997, RM-9999
- gate-needs-proof (5): RM-9962, RM-9972, RM-9973, RM-9975, RM-9998
- contract-needs-surface (6): RM-9956, RM-9979, RM-9980, RM-9981, RM-9982, RM-9992
- policy-needs-human (2): RM-9987, RM-10000

## WS18/19/20

- WS18 RM-1851..1900 -> `write_h_security` (+ catalog).
  Gate-needs-proof: RM-1852, 1854, 1855, 1856, 1857,
  1858, 1859, 1860, 1861, 1862, 1871, 1879, 1890, 1896.
  Policy-needs-human: RM-1888, 1895. Rest model-written.
- WS19 RM-1901..1950 -> `rm-plugin::write_h_sdk` +
  `write_h_marketplace`. Contract-needs-surface:
  RM-1914, 1936, 1937, 1938, 1946. Policy-needs-human:
  RM-1907, 1933, 1945, 1948. Rest model-written.
- WS20 RM-1951..2000 -> `write_h_docs` + `write_h_business`
  + `write_h_access` + `write_h_release`/`write_h_support`.
  Contract-needs-surface: RM-1954, 1976, 1977, 1980.
  Policy-needs-human: RM-1978, 1982. Rest model-written.

## Honest limits

1. No wiring: no `lib.rs` edits in this slice; modules
   are self-contained (std + serde) for one-line wiring.
2. No CI, no local build/test (user order + workspace
   law): compile/clippy/fmt/test verdicts are fix-phase.
3. No fake externals: signing keys, TLS, hosting,
   payments, WASM/native plugin runtime, editor/web
   surfaces, measured benchmarks, drills and staffing
   remain external; gates refuse to pass without them.
4. Prior-slice overlap (security/plugin/product/trust/
   g-gh claims) must be adjudicated before any counting;
   this slice deepens/completes, it does not recount.
