# Domain D — Rigging, Animation & Simulation

Range: RM-5001 to RM-6000. 20 workstreams × 50 dimensions. Goal: make character performance and physical motion a native production strength.

| Workstream | Cell range | Major outcome | Proof artifact |
| --- | --- | --- | --- |
| D01 Skeleton model | RM-5001–RM-5050 | Bones, joints, bind poses, and stable IDs are durable across import/export. | Skeleton round-trip fixtures. |
| D02 Skinning | RM-5051–RM-5100 | Linear and dual-quaternion skinning are deterministic and validated. | Skin deformation golden poses. |
| D03 Rig builder and control rigs | RM-5101–RM-5150 | Reusable control rigs can be composed and inspected without DCC dependency. | Rig-builder example and validation report. |
| D04 Auto-rigging | RM-5151–RM-5200 | Humanoid meshes can be auto-rigged with confidence and repair guidance. | Auto-rig acceptance character. |
| D05 IK and constraints | RM-5201–RM-5250 | IK, pole vectors, limits, foot planting, and constraints solve predictably. | Constraint and IK regression scenes. |
| D06 Retargeting | RM-5251–RM-5300 | Animation moves between proportionally different rigs without silent drift. | Retarget comparison and pose hashes. |
| D07 Facial rig | RM-5301–RM-5350 | Jaw, eyes, brows, lids, and blend shapes are first-class and editable. | Facial rig acceptance fixture. |
| D08 Lip-sync and visemes | RM-5351–RM-5400 | Audio/subtitle timing drives coherent mouth shapes and expressions. | Lip-sync golden clips. |
| D09 Locomotion | RM-5401–RM-5450 | Idle, walk, run, turn, stop, and root motion work as a production set. | Locomotion acceptance scene. |
| D10 State machines | RM-5451–RM-5500 | Character states, transitions, and blend trees are inspectable and deterministic. | State-machine trace fixtures. |
| D11 Timeline and clips | RM-5501–RM-5550 | Clips, tracks, shots, events, and nested sequences share one timeline model. | Timeline integration tests. |
| D12 Curve editor | RM-5551–RM-5600 | Curves, tangents, layers, and easing are editable and scriptable. | Curve-editor golden states. |
| D13 Procedural animation | RM-5601–RM-5650 | Noise, springs, drivers, and secondary motion remain deterministic. | Procedural animation fixtures. |
| D14 Crowds | RM-5651–RM-5700 | Many characters share assets while varying phase, motion, and appearance. | Crowd performance benchmark. |
| D15 Physics rigid bodies | RM-5701–RM-5750 | Bodies, colliders, joints, forces, and contacts are production-bounded. | Physics determinism fixtures. |
| D16 Cloth and hair | RM-5751–RM-5800 | Cloth/hair simulation is cacheable, budgeted, and visually credible. | Cloth/hair acceptance scenes. |
| D17 Particles and destruction | RM-5801–RM-5850 | Effects, debris, and fracture hooks are deterministic and renderable. | Effect scene and replay hashes. |
| D18 Simulation caching | RM-5851–RM-5900 | Simulation can be baked, resumed, invalidated, and verified. | Cache invalidation and replay tests. |
| D19 Animation compression and export | RM-5901–RM-5950 | Animation remains faithful after compression, baking, and interchange. | Export comparison report. |
| D20 Character validation | RM-5951–RM-6000 | Rigs, clips, skinning, facial data, and retargeting are checked before render. | Character preflight report. |
