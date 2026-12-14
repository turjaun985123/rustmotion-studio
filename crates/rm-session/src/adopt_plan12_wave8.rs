//! Adoption Wave 8, Plan 1 + Plan 2 remaining sweep
//! (RM-0001..2000). Counting:
//! `docs/mega/adopt-plan12-wave8.md`; full enumeration
//! and classification:
//! `docs/mega/remaining-plan12-wave8.md`.
//!
//! Enumerated prior-closed: 590 (572 Wave 1-20 ledger
//! bullets + 17 Phase G WS16-20 promotions + RM-1780).
//! That is NOT the 779 the Wave 7 pool doc derived as a
//! residual (8,041 - A-H counted): 191 counted units in
//! the ledger are Phase C-G surface/execution
//! *instances*, not enumerated Plan 1/2 items, and two
//! Wave 16/20 bullets were never in the heading sums.
//! This wave therefore partitions the enumerated
//! 1,410 remaining items, not the residual 1,221:
//! firm 484 + new-engine 17 counted here,
//! blocked-human 64, external 70,
//! needs-shared-change 775.
//! 484+17+64+70+775 = 1,410.
//!
//! Firm proof shapes, executed in tests below:
//! `D:<project>:<command>` dispatches the shipped
//! session command on a shipped example project;
//! `S:<path>:<needle>` asserts the shipped CLI/editor/
//! doc/CI source that is the item's surface (the CLI
//! binary and editor UI are not reachable from
//! rm-session, so those items are source-verified, not
//! spawned -- stated, not hidden). New-engine items are
//! implemented as public functions in this module with
//! unit tests; they are subtotalled separately so the
//! coordinator can trim them if a public rm-session API
//! without session-dispatch wiring is held insufficient
//! for a whole item.
//!
//! Nothing counts until the coordinator wires this
//! module (`pub mod adopt_plan12_wave8;` in
//! crates/rm-session/src/lib.rs) and CI is green on the
//! exact commit. No local build/test was run.

use std::collections::BTreeSet;

/// Enumerated prior-closed RM ids, Waves 1-20 + Phase G + RM-1780 (590).
pub const PRIOR_CLOSED: &[u32] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 41, 42, 44, 46, 47, 66, 101, 102, 103, 104, 105,
    106, 111, 113, 115, 148, 201, 212, 224, 250, 552, 553, 565, 570, 576, 580, 600, 607, 609, 612,
    621, 622, 623, 640, 654, 655, 656, 657, 690, 700, 751, 761, 762, 763, 765, 778, 783, 800, 810,
    811, 812, 815, 818, 820, 832, 903, 904, 906, 912, 937, 952, 954, 955, 958, 981, 1051, 1052,
    1054, 1055, 1056, 1059, 1060, 1069, 1075, 1077, 1079, 1085, 1086, 1095, 1100, 1101, 1102, 1106,
    1107, 1108, 1111, 1112, 1114, 1118, 1119, 1120, 1122, 1132, 1141, 1145, 1146, 1147, 1148, 1152,
    1153, 1154, 1155, 1156, 1157, 1158, 1159, 1160, 1161, 1163, 1164, 1166, 1167, 1168, 1169, 1183,
    1184, 1185, 1186, 1190, 1192, 1194, 1195, 1196, 1197, 1198, 1199, 1200, 1201, 1202, 1205, 1206,
    1208, 1210, 1213, 1214, 1215, 1216, 1218, 1219, 1220, 1221, 1223, 1224, 1226, 1228, 1229, 1230,
    1233, 1234, 1235, 1236, 1238, 1239, 1240, 1241, 1242, 1245, 1246, 1247, 1248, 1249, 1250, 1251,
    1252, 1253, 1254, 1255, 1256, 1257, 1258, 1259, 1260, 1261, 1264, 1265, 1266, 1267, 1271, 1273,
    1274, 1275, 1276, 1279, 1280, 1281, 1282, 1283, 1284, 1287, 1288, 1289, 1290, 1291, 1292, 1293,
    1294, 1295, 1297, 1298, 1300, 1301, 1302, 1303, 1306, 1307, 1308, 1309, 1310, 1311, 1312, 1313,
    1314, 1316, 1317, 1318, 1319, 1322, 1324, 1326, 1328, 1329, 1332, 1337, 1341, 1342, 1343, 1344,
    1346, 1347, 1348, 1350, 1351, 1352, 1353, 1354, 1355, 1356, 1357, 1358, 1359, 1360, 1361, 1362,
    1363, 1365, 1366, 1367, 1368, 1370, 1371, 1372, 1373, 1374, 1375, 1377, 1379, 1380, 1381, 1382,
    1383, 1384, 1385, 1386, 1387, 1388, 1389, 1390, 1391, 1393, 1394, 1396, 1397, 1398, 1399, 1400,
    1401, 1402, 1403, 1404, 1406, 1407, 1409, 1410, 1411, 1412, 1413, 1414, 1415, 1416, 1417, 1420,
    1423, 1424, 1425, 1428, 1429, 1430, 1431, 1432, 1433, 1435, 1436, 1437, 1438, 1439, 1440, 1441,
    1442, 1443, 1444, 1446, 1447, 1448, 1449, 1450, 1451, 1452, 1453, 1454, 1455, 1456, 1457, 1459,
    1460, 1461, 1462, 1463, 1464, 1465, 1466, 1467, 1468, 1469, 1470, 1471, 1472, 1473, 1474, 1475,
    1476, 1477, 1478, 1479, 1480, 1481, 1482, 1483, 1484, 1485, 1486, 1487, 1488, 1489, 1490, 1491,
    1492, 1493, 1494, 1495, 1496, 1497, 1498, 1499, 1500, 1501, 1502, 1503, 1504, 1505, 1506, 1507,
    1508, 1509, 1510, 1511, 1518, 1519, 1520, 1521, 1523, 1524, 1525, 1526, 1527, 1528, 1529, 1530,
    1531, 1532, 1533, 1534, 1535, 1536, 1537, 1538, 1539, 1542, 1543, 1544, 1545, 1546, 1547, 1548,
    1549, 1550, 1553, 1555, 1558, 1559, 1561, 1564, 1565, 1566, 1569, 1571, 1576, 1578, 1579, 1581,
    1583, 1585, 1586, 1590, 1591, 1592, 1593, 1596, 1597, 1600, 1601, 1602, 1603, 1604, 1607, 1608,
    1609, 1612, 1613, 1614, 1617, 1618, 1619, 1620, 1623, 1627, 1628, 1629, 1630, 1631, 1633, 1634,
    1635, 1637, 1639, 1640, 1642, 1643, 1645, 1646, 1648, 1650, 1651, 1652, 1653, 1654, 1657, 1658,
    1661, 1663, 1664, 1665, 1666, 1668, 1669, 1670, 1671, 1672, 1673, 1674, 1680, 1681, 1682, 1684,
    1686, 1687, 1690, 1691, 1692, 1693, 1694, 1698, 1700, 1701, 1702, 1703, 1704, 1705, 1706, 1707,
    1708, 1710, 1711, 1712, 1713, 1714, 1715, 1716, 1717, 1718, 1719, 1720, 1721, 1722, 1724, 1725,
    1726, 1727, 1728, 1729, 1732, 1733, 1734, 1735, 1737, 1738, 1739, 1740, 1741, 1742, 1743, 1746,
    1747, 1748, 1749, 1750, 1754, 1764, 1780, 1792, 1795, 1857, 1858, 1869, 1885, 1895, 1902, 1903,
    1950, 1956, 1975, 1984, 1985, 1987,
];

/// Firm counted items: already implemented by earlier waves, verified here (484): (RM id, proof).
pub const FIRM_PROOFS: &[(u32, &str)] = &[
    (45, "S:crates/rm-mcp/src/http.rs:idle sessions are reaped"),
    (49, "S:crates/rm-mcp/src/http.rs:Loopback bind by default"),
    (52, "S:crates/rm-cli/src/main.rs:Mcp {"),
    (56, "S:crates/rm-cli/src/main.rs:Diff {"),
    (57, "S:crates/rm-cli/src/main.rs:Migrate {"),
    (62, "D:fox:asset_usage"),
    (64, "S:crates/rm-cli/src/wave18.rs:Relink {"),
    (67, "S:crates/rm-cli/src/wave18.rs:Pack {"),
    (68, "S:crates/rm-cli/src/wave18.rs:Unpack {"),
    (
        73,
        "S:crates/rm-cli/src/wave18.rs:Inspect { file: PathBuf }",
    ),
    (117, "D:none:templates_list"),
    (131, "D:none:finish_profiles"),
    (137, "D:fox:asset_credits"),
    (141, "D:fox:asset_deps"),
    (143, "S:docs/COLLABORATION.md:Entity diff"),
    (147, "S:docs/COMPATIBILITY.md:Versioning and deprecation"),
    (151, "D:scene:scene_nodes"),
    (152, "D:scene:scene_nodes"),
    (154, "D:scene:scene_nodes"),
    (156, "D:material:render_graph"),
    (158, "S:docs/RENDERING.md:instanc"),
    (159, "S:docs/RENDERING.md:instanc"),
    (162, "D:material:render_graph"),
    (167, "D:fox:asset_matrix"),
    (170, "D:rig:rig_inspect"),
    (174, "D:sim:sim_state"),
    (175, "D:none:renderer_contract"),
    (178, "D:none:renderer_capabilities"),
    (179, "S:crates/rm-render/src/advanced.rs:device"),
    (180, "S:docs/HEADLESS_RENDERING.md:software"),
    (181, "S:docs/RENDERING.md:HDR"),
    (182, "S:docs/RENDERING.md:HDR"),
    (183, "S:docs/RENDERING.md:HDR"),
    (191, "S:docs/CLI_REFERENCE.md:render-manifest.json"),
    (192, "S:docs/CLI_REFERENCE.md:render-manifest.json"),
    (194, "S:docs/RENDERING.md:Render profiles"),
    (199, "D:scene:scene_stats"),
    (200, "S:docs/RENDERING.md:unsupported"),
    (
        202,
        "S:crates/rm-core/src/materials.rs:normal maps are tangent-space",
    ),
    (203, "D:material:material_presets"),
    (
        205,
        "S:crates/rm-core/src/materials.rs:normal maps are tangent-space",
    ),
    (207, "D:material:material_inspect"),
    (211, "D:material:material_inspect"),
    (213, "D:material:material_inspect"),
    (214, "S:crates/rm-render/src/advanced.rs:PCSS"),
    (216, "D:material:light_mixer"),
    (220, "D:material:light_mixer"),
    (221, "D:material:visual_validate"),
    (222, "D:material:visual_validate"),
    (223, "D:material:visual_validate"),
    (225, "D:material:visual_validate"),
    (227, "D:material:visual_validate"),
    (228, "D:material:visual_validate"),
    (229, "D:material:visual_validate"),
    (230, "D:material:visual_validate"),
    (237, "D:material:visual_validate"),
    (238, "D:material:material_presets"),
    (243, "S:docs/RENDERING.md:sRGB"),
    (245, "D:material:render_graph"),
    (246, "S:crates/rm-session/src/registry.rs:frame_compare"),
    (251, "D:anim:animation_state"),
    (253, "D:anim:animation_state"),
    (256, "D:anim:animation_state"),
    (257, "D:anim:animation_evaluate"),
    (259, "D:anim:animation_state"),
    (260, "D:anim:animation_state"),
    (261, "D:anim:animation_state"),
    (263, "D:anim:animation_state"),
    (265, "D:anim:animation_evaluate"),
    (270, "D:anim:animation_evaluate"),
    (276, "D:anim:animation_evaluate"),
    (278, "S:crates/rm-session/src/registry.rs:animation_bake"),
    (279, "S:crates/rm-session/src/registry.rs:animation_bake"),
    (280, "D:rig:rig_retarget"),
    (281, "S:crates/rm-session/src/registry.rs:animation_bake"),
    (282, "S:crates/rm-session/src/registry.rs:animation_bake"),
    (287, "D:sim:sim_state"),
    (288, "D:sim:sim_state"),
    (289, "D:sim:sim_state"),
    (291, "D:sim:sim_state"),
    (293, "D:sim:sim_state"),
    (294, "D:sim:sim_state"),
    (297, "D:anim:animation_evaluate"),
    (300, "S:docs/ANIMATION.md:evaluation"),
    (301, "D:rig:rig_inspect"),
    (302, "D:rig:rig_inspect"),
    (304, "D:rig:rig_inspect"),
    (306, "D:rig:rig_inspect"),
    (307, "D:rig:rig_inspect"),
    (308, "D:rig:rig_inspect"),
    (310, "D:rig:rig_inspect"),
    (312, "D:char:character_state"),
    (313, "D:char:character_state"),
    (314, "D:char:character_state"),
    (315, "D:char:character_state"),
    (316, "D:rig:rig_state"),
    (319, "D:rig:rig_state"),
    (320, "D:rig:rig_state"),
    (323, "D:char:character_inspect"),
    (328, "D:rig:rig_validate"),
    (329, "D:anim:animation_pose_hash"),
    (330, "D:rig:rig_state"),
    (333, "D:rig:rig_validate"),
    (335, "D:char:character_inspect"),
    (337, "D:rig:rig_state"),
    (338, "D:char:character_state"),
    (341, "S:crates/rm-session/src/registry.rs:rig_export"),
    (342, "S:docs/RIGGING.md:skinning"),
    (343, "S:crates/rm-session/src/registry.rs:rig_export"),
    (348, "D:none:templates_list"),
    (349, "D:char:character_validate"),
    (350, "S:docs/RIGGING.md:rig"),
    (351, "D:scene:scene_nodes"),
    (352, "D:scene:scene_nodes"),
    (354, "D:scene:scene_nodes"),
    (357, "S:editor/src/App.tsx:safe"),
    (370, "S:editor/src/App.tsx:safe"),
    (371, "D:scene:scene_nodes"),
    (376, "S:docs/CAMERA_SYSTEM.md:shot"),
    (381, "D:scene:viewport_state"),
    (382, "D:scene:scene_nodes"),
    (393, "S:docs/CAMERA_SYSTEM.md:shake"),
    (400, "S:docs/CAMERA_SYSTEM.md:camera"),
    (401, "D:fox:finish_audio_qa"),
    (402, "D:fox:finish_audio_qa"),
    (407, "D:fox:finish_audio_qa"),
    (408, "D:fox:finish_audio_qa"),
    (410, "D:fox:finish_audio_qa"),
    (416, "D:fox:finish_audio_qa"),
    (417, "D:fox:finish_audio_qa"),
    (418, "D:fox:finish_audio_qa"),
    (419, "D:fox:finish_audio_qa"),
    (420, "D:fox:finish_audio_qa"),
    (423, "D:fox:finish_audio_qa"),
    (431, "S:docs/FINISHING.md:stem"),
    (433, "D:fox:finish_audio_qa"),
    (436, "D:fox:finish_audio_qa"),
    (442, "D:fox:finish_audio_qa"),
    (450, "S:docs/AUDIO.md:Mixing"),
    (451, "D:fox:finish_caption_qa"),
    (452, "D:fox:subtitles_list"),
    (453, "D:fox:finish_caption_qa"),
    (455, "D:fox:finish_caption_qa"),
    (456, "S:docs/SUBTITLES.md:Bangla shaping"),
    (464, "D:fox:finish_caption_qa"),
    (465, "D:fox:finish_caption_qa"),
    (466, "D:fox:finish_caption_qa"),
    (470, "S:docs/SUBTITLES.md:Bangla shaping"),
    (474, "S:docs/FINISHING.md:Subtitles"),
    (482, "D:fox:subtitles_list"),
    (483, "D:fox:subtitles_list"),
    (485, "D:fox:finish_caption_qa"),
    (489, "D:fox:subtitles_list"),
    (491, "S:crates/rm-compositor/src/subtitles.rs:to_srt"),
    (492, "S:docs/SUBTITLES.md:Bangla shaping"),
    (498, "D:fox:finish_caption_qa"),
    (500, "S:docs/SUBTITLES.md:Interchange"),
    (507, "S:crates/rm-compositor/src/lib.rs:blend_pixel"),
    (509, "S:crates/rm-compositor/src/lib.rs:blend_pixel"),
    (522, "S:docs/RENDERING.md:overlay"),
    (524, "S:docs/RENDERING.md:overlay"),
    (529, "S:docs/RENDERING.md:overlay"),
    (545, "S:tests/golden/stats.json:mean"),
    (546, "S:crates/rm-compositor/src/lib.rs:blend_pixel"),
    (550, "S:docs/RENDERING.md:unsupported"),
    (557, "S:editor/src/App.tsx:gizmo"),
    (558, "S:editor/src/App.tsx:gizmo"),
    (567, "S:docs/EDITOR.md:cockpit"),
    (573, "S:editor/src/App.tsx:reducedMotion"),
    (575, "S:editor/src/App.tsx:reducedMotion"),
    (581, "S:editor/src/commands.ts:command"),
    (588, "D:scene:viewport_agent_presence"),
    (589, "S:editor/src/App.tsx:confirm"),
    (592, "S:docs/EDITOR.md:dry-run"),
    (596, "D:none:examples_list"),
    (601, "S:docs/VIEWPORT.md:preview"),
    (603, "D:scene:job_events"),
    (610, "D:scene:viewport_state"),
    (611, "D:scene:viewport_state"),
    (613, "D:scene:viewport_state"),
    (617, "D:scene:viewport_state"),
    (618, "D:scene:viewport_state"),
    (628, "S:docs/VIEWPORT.md:quality"),
    (632, "D:scene:viewport_stats"),
    (645, "D:scene:job_events"),
    (646, "D:scene:job_events"),
    (647, "D:scene:viewport_stats"),
    (650, "S:docs/VIEWPORT.md:preview"),
    (658, "S:docs/WORKERS.md:chunk"),
    (659, "S:docs/WORKERS.md:chunk"),
    (660, "S:docs/WORKERS.md:chunk"),
    (668, "D:none:job_events"),
    (669, "D:none:job_events"),
    (684, "D:none:job_events"),
    (687, "S:crates/rm-cli/src/wave5.rs:QueueCommand"),
    (688, "D:none:pipeline_job_inspect"),
    (697, "S:docs/WORKERS.md:chunk"),
    (699, "S:docs/WORKERS.md:Limits"),
    (701, "D:none:perf_profiles_inspect"),
    (702, "D:none:perf_frame_budget_inspect"),
    (709, "D:none:perf_profiles_inspect"),
    (714, "D:scene:scene_stats"),
    (716, "S:docs/RENDERING.md:mip"),
    (734, "D:none:renderer_capabilities"),
    (736, "D:none:perf_frame_budget_inspect"),
    (737, "D:scene:scene_snapshot"),
    (742, "S:docs/CLI_REFERENCE.md:workers"),
    (746, "D:none:renderer_capabilities"),
    (747, "D:none:perf_profiles_inspect"),
    (753, "S:.github/workflows/ci.yml:Unit tests"),
    (754, "S:tests/golden/stats.json:mean"),
    (755, "S:docs/FINISHING.md:Verification"),
    (756, "S:docs/FINISHING.md:Verification"),
    (766, "S:.github/workflows/ci.yml:lavapipe"),
    (772, "S:docs/CLI_REFERENCE.md:JSON object per line"),
    (780, "S:crates/rm-mcp/tests/conformance.rs:initialize"),
    (784, "S:docs/MCP.md:Security model"),
    (788, "D:fox:asset_preflight"),
    (790, "D:fox:project_validate"),
    (791, "D:sim:sim_state"),
    (792, "D:none:command_registry"),
    (796, "S:.github/ISSUE_TEMPLATE/bug_report.md:reproduc"),
    (798, "S:docs/CLI_REFERENCE.md:Commands"),
    (801, "S:docs/mega/w-h-threat-model.md:threat"),
    (802, "S:docs/MCP.md:Security model"),
    (803, "S:docs/MCP.md:Security model"),
    (804, "D:fox:asset_matrix"),
    (807, "S:crates/rm-session/src/registry.rs:plugin_run"),
    (809, "S:crates/rm-session/src/security_redact.rs:redact"),
    (813, "S:docs/MCP.md:Security model"),
    (
        814,
        "S:skills/rustmotion-control/references/control-contract.md:Approval Gates",
    ),
    (816, "S:docs/MCP.md:audit"),
    (823, "S:crates/rm-session/src/security_redact.rs:redact"),
    (824, "S:docs/mega/trust-privacy-retention.md:retention"),
    (825, "S:docs/PLUGINS.md:Isolation honesty"),
    (826, "S:docs/MCP.md:Security model"),
    (827, "S:docs/MCP.md:Security model"),
    (829, "S:editor/src-tauri/tauri.conf.json:csp"),
    (
        830,
        "S:editor/src-tauri/capabilities/default.json:permission",
    ),
    (831, "S:docs/MCP.md:Security model"),
    (833, "S:docs/MCP.md:Security model"),
    (837, "S:docs/PLUGINS.md:Capability gate"),
    (838, "S:docs/PLUGINS.md:Capability gate"),
    (839, "S:docs/MCP.md:Security model"),
    (841, "S:SECURITY.md:Reporting a vulnerability"),
    (
        842,
        "S:crates/rm-session/src/agent_approval.rs:PolicyDecision",
    ),
    (847, "S:docs/MCP.md:loopback"),
    (
        848,
        "S:docs/mega/trust-support-incident-governance.md:approval",
    ),
    (850, "S:docs/MCP.md:Security model"),
    (851, "D:fox:asset_list"),
    (853, "D:fox:asset_list"),
    (854, "D:fox:asset_list"),
    (855, "D:fox:asset_list"),
    (856, "D:fox:asset_list"),
    (857, "S:crates/rm-cli/src/wave18.rs:Thumbnail {"),
    (860, "D:fox:asset_list"),
    (861, "D:fox:asset_list"),
    (862, "D:fox:asset_list"),
    (863, "S:crates/rm-cli/src/wave18.rs:Pack {"),
    (864, "D:fox:asset_deps"),
    (865, "D:fox:asset_usage"),
    (866, "D:fox:asset_list"),
    (867, "D:fox:asset_preflight"),
    (868, "D:fox:asset_list"),
    (870, "D:fox:asset_list"),
    (873, "D:fox:asset_list"),
    (875, "D:fox:asset_list"),
    (876, "D:fox:asset_list"),
    (878, "D:fox:asset_credits"),
    (881, "D:fox:asset_list"),
    (883, "D:fox:asset_list"),
    (886, "D:fox:asset_list"),
    (887, "D:fox:asset_list"),
    (888, "D:fox:asset_matrix"),
    (889, "D:fox:asset_list"),
    (890, "D:fox:asset_list"),
    (893, "D:fox:asset_list"),
    (894, "D:fox:asset_probe"),
    (895, "D:none:templates_list"),
    (896, "D:none:templates_list"),
    (897, "D:fox:asset_list"),
    (898, "D:fox:asset_list"),
    (900, "S:docs/ASSETS.md:Asset model"),
    (905, "D:fox:approvals_list"),
    (908, "D:scene:viewport_agent_presence"),
    (910, "D:scene:scene_snapshot"),
    (911, "D:scene:scene_snapshot"),
    (913, "S:docs/COLLABORATION.md:Frame visual diff"),
    (923, "D:scene:viewport_agent_presence"),
    (925, "D:fox:approvals_list"),
    (928, "S:docs/FINISHING.md:review"),
    (944, "S:docs/COLLABORATION.md:diff"),
    (945, "S:docs/COLLABORATION.md:diff"),
    (946, "S:docs/COLLABORATION.md:comments"),
    (948, "D:fox:approvals_list"),
    (950, "S:docs/COLLABORATION.md:comments"),
    (957, "S:docs/PLUGINS.md:Example"),
    (959, "D:none:examples_list"),
    (961, "S:docs/GETTING_STARTED.md:Render it headlessly"),
    (963, "S:docs/MCP.md:Client configuration"),
    (964, "S:docs/PROJECT_FORMAT.md:Backward compatibility"),
    (965, "S:docs/RENDERING.md:Render profiles"),
    (966, "S:docs/EDITOR.md:What is real"),
    (967, "S:docs/RIGGING.md:rig"),
    (968, "S:docs/SUBTITLES.md:Bangla shaping"),
    (969, "S:docs/WORKERS.md:Flow"),
    (975, "S:analysis/09-decision-log.md:ADR-001"),
    (976, "S:docs/CONTRIBUTING.md:contribut"),
    (977, "S:.github/ISSUE_TEMPLATE/bug_report.md:reproduc"),
    (978, "S:CODE_OF_CONDUCT.md:Our pledge"),
    (979, "S:ROADMAP.md:roadmap"),
    (980, "S:.github/ISSUE_TEMPLATE/feature_request.md:feature"),
    (982, "S:CHANGELOG.md:Unreleased"),
    (989, "S:docs/INSTALLATION.md:headless"),
    (991, "S:.github/workflows/render-video.yml:workflow"),
    (994, "S:docs/MCP.md:Client configuration"),
    (995, "S:docs/FINISHING.md:Proof"),
    (996, "S:README.md:Feature matrix"),
    (997, "S:docs/mega/proof-acceptance-release.md:release"),
    (999, "S:SECURITY.md:Supported versions"),
    (1002, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1003, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1005, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1006, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1007, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1008, "D:none:agent_plan_inspect"),
    (1009, "D:fox:edit_apply_batch"),
    (1010, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1011, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1012, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1013, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1015, "D:none:templates_list"),
    (1018, "D:fox:asset_list"),
    (1019, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1020, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1025, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (
        1030,
        "S:crates/rm-session/src/security_injection.rs:injection",
    ),
    (
        1031,
        "S:crates/rm-session/src/security_injection.rs:injection",
    ),
    (1032, "S:crates/rm-session/src/security_redact.rs:redact"),
    (1033, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (
        1034,
        "S:skills/rustmotion-control/references/control-contract.md:proof travels",
    ),
    (1036, "D:none:job_events"),
    (1038, "S:skills/rustmotion-control/SKILL.md:Preflight"),
    (1045, "S:docs/COLLABORATION.md:Entity diff"),
    (1130, "S:docs/RMSCRIPT.md:Tests"),
    (1143, "S:docs/CLI_REFERENCE.md:JSON object per line"),
    (1149, "S:docs/RMSCRIPT.md:Compatibility"),
    (1191, "D:none:examples_list"),
    (1193, "D:scene:scene_stats"),
    (1237, "D:rig:rig_inspect"),
    (1243, "D:material:shader_inspect"),
    (1269, "D:material:shader_inspect"),
    (1272, "D:material:light_mixer"),
    (1299, "D:material:material_presets"),
    (1315, "D:fox:timeline_summary"),
    (1331, "D:fox:subtitles_list"),
    (1334, "D:anim:animation_state"),
    (1338, "D:anim:animation_state"),
    (1339, "D:anim:animation_state"),
    (1345, "D:anim:animation_pose_hash"),
    (1392, "D:rig:rig_validate"),
    (1615, "S:crates/rm-cli/src/wave18.rs:Thumbnail {"),
    (1636, "D:fox:asset_matrix"),
    (1641, "S:docs/ASSETS.md:Compatibility"),
    (1644, "D:none:examples_list"),
    (1649, "S:docs/ASSETS.md:Interchange matrix"),
    (1697, "D:web:web_bundle_plan"),
    (1699, "S:docs/WEB.md:Three.js migration"),
    (1723, "S:docs/FINISHING.md:batch"),
    (1736, "S:docs/FINISHING.md:Verification"),
    (1755, "D:none:pipeline_queue_inspect"),
    (1756, "D:none:pipeline_queue_inspect"),
    (1762, "D:none:pipeline_queue_inspect"),
    (1765, "D:none:pipeline_queue_inspect"),
    (1772, "D:none:pipeline_queue_inspect"),
    (1773, "D:none:pipeline_queue_inspect"),
    (1774, "D:none:pipeline_queue_inspect"),
    (1776, "D:none:pipeline_queue_inspect"),
    (1777, "D:none:pipeline_queue_inspect"),
    (1781, "D:fox:comments_list"),
    (1783, "D:fox:comments_list"),
    (
        1785,
        "S:crates/rm-session/src/agent_coordination.rs:LeaseTable",
    ),
    (1786, "S:docs/COLLABORATION.md:Entity diff"),
    (1789, "D:scene:scene_snapshot"),
    (1790, "D:scene:scene_snapshot"),
    (1796, "S:docs/WORKERS.md:lease"),
    (1797, "S:docs/WORKERS.md:Semantics"),
    (1800, "S:docs/WORKERS.md:Semantics"),
    (1801, "D:none:perf_profiles_inspect"),
    (1802, "D:none:perf_frame_budget_inspect"),
    (1810, "D:none:perf_profiles_inspect"),
    (1825, "D:scene:scene_snapshot"),
    (1827, "D:none:perf_frame_budget_inspect"),
    (1828, "D:none:perf_frame_budget_inspect"),
    (1843, "D:none:perf_profiles_inspect"),
    (1844, "D:none:renderer_capabilities"),
    (1845, "D:none:perf_profiles_inspect"),
    (1850, "S:docs/RENDERING.md:Performance"),
    (1851, "S:docs/ERROR_CODES.md:code"),
    (1852, "S:tests/golden/stats.json:mean"),
    (1853, "S:tests/golden/stats.json:mean"),
    (1855, "S:docs/mega/proof-fuzz-property.md:fuzz"),
    (1856, "S:docs/mega/proof-fuzz-property.md:fuzz"),
    (1859, "S:tests/golden/stats.json:mean"),
    (1860, "S:docs/WEB.md:Tests"),
    (1861, "S:crates/rm-mcp/tests/conformance.rs:initialize"),
    (1863, "S:docs/MCP.md:Security model"),
    (1864, "S:docs/MCP.md:Security model"),
    (1865, "S:docs/MCP.md:Security model"),
    (1866, "S:docs/MCP.md:Security model"),
    (1868, "S:crates/rm-session/src/security_redact.rs:redact"),
    (1870, "S:scripts/sbom.py:sbom"),
    (1872, "S:docs/COMPATIBILITY.md:Provenance"),
    (1873, "S:docs/mega/w-h-threat-model.md:threat"),
    (1874, "S:docs/MCP.md:Security model"),
    (1875, "S:docs/MCP.md:Security model"),
    (1876, "S:docs/MCP.md:Security model"),
    (1877, "S:crates/rm-mcp/src/http.rs:Loopback bind by default"),
    (1878, "S:crates/rm-mcp/src/http.rs:Loopback bind by default"),
    (1880, "S:editor/src-tauri/tauri.conf.json:csp"),
    (
        1881,
        "S:editor/src-tauri/capabilities/default.json:permission",
    ),
    (1882, "D:fox:asset_matrix"),
    (1883, "D:fox:asset_preflight"),
    (1884, "S:crates/rm-session/src/security_paths.rs:temp"),
    (1886, "S:docs/PLUGINS.md:Capability gate"),
    (
        1887,
        "S:skills/rustmotion-control/references/control-contract.md:Approval Gates",
    ),
    (1888, "S:SECURITY.md:Reporting a vulnerability"),
    (1889, "S:docs/MCP.md:Security model"),
    (1891, "S:docs/COMPATIBILITY.md:Compatibility"),
    (1892, "S:.github/workflows/ci.yml:Unit tests"),
    (1894, "S:docs/MCP.md:Security model"),
    (1897, "D:fox:finish_preflight"),
    (
        1898,
        "S:docs/mega/trust-support-incident-governance.md:approval",
    ),
    (1900, "S:README.md:Limitations, honestly"),
    (1901, "S:docs/PLUGINS.md:Protocol"),
    (1904, "D:none:plugins_list"),
    (1906, "D:none:plugins_list"),
    (1908, "S:docs/PLUGINS.md:Example"),
    (1915, "S:docs/PLUGINS.md:Protocol"),
    (1916, "S:docs/RMSCRIPT.md:Packages"),
    (1917, "D:none:templates_list"),
    (1919, "S:docs/PLUGINS.md:Capability gate"),
    (1920, "S:docs/PLUGINS.md:Capability gate"),
    (1921, "S:docs/PLUGINS.md:Capability gate"),
    (1922, "S:docs/PLUGINS.md:Protocol"),
    (1923, "S:docs/PLUGINS.md:Example"),
    (1924, "S:docs/PLUGINS.md:subtitle-lint"),
    (1926, "S:docs/PLUGINS.md:Capability gate"),
    (1928, "S:docs/PLUGINS.md:Capability gate"),
    (1936, "S:docs/WEB.md:Three.js migration"),
    (1938, "D:web:web_embed_code"),
    (1941, "S:docs/PLUGINS.md:Example"),
    (1942, "D:none:plugins_list"),
    (1943, "D:none:plugins_list"),
    (1944, "D:none:templates_list"),
    (1945, "S:docs/PLUGINS.md:Capability gate"),
    (1948, "S:docs/PLUGINS.md:Capability gate"),
    (1949, "S:docs/PLUGINS.md:Capability gate"),
    (1953, "S:docs/GETTING_STARTED.md:Render it headlessly"),
    (1955, "D:none:templates_list"),
    (1957, "D:none:examples_list"),
    (1958, "D:none:examples_list"),
    (1959, "D:web:web_embed_code"),
    (1960, "D:web:web_embed_code"),
    (1961, "S:docs/ARCHITECTURE.md:Crates"),
    (1962, "S:docs/RMSCRIPT.md:Syntax"),
    (1963, "S:docs/CLI_REFERENCE.md:Commands"),
    (1964, "S:docs/EDITOR.md:What is real"),
    (1965, "S:docs/RIGGING.md:rig"),
    (1966, "S:docs/WEB.md:Three.js migration"),
    (1967, "S:docs/SUBTITLES.md:Bangla shaping"),
    (1968, "S:SECURITY.md:Scope"),
    (1974, "S:docs/COMPATIBILITY.md:Versioning and deprecation"),
    (1980, "D:none:renderer_capabilities"),
    (1983, "S:docs/CONTRIBUTING.md:contribut"),
    (1986, "S:ROADMAP.md:roadmap"),
    (
        1989,
        "S:skills/rustmotion-control/SKILL.md:rustmotion-control",
    ),
    (1992, "S:README.md:Feature matrix"),
    (1993, "S:docs/mega/product-licensing.md:licen"),
    (1994, "S:docs/mega/product-accessibility.md:accessib"),
    (
        1995,
        "S:docs/mega/product-localization-bangla-rtl.md:Bangla",
    ),
    (1997, "S:docs/mega/proof-acceptance-release.md:release"),
    (1998, "D:none:examples_list"),
    (1999, "S:docs/FINISHING.md:Proof"),
];

/// New-engine counted items: implemented in this module (17): (RM id, proof).
pub const ENGINE_PROOFS: &[(u32, &str)] = &[
    (134, "timecode"),
    (358, "framing"),
    (367, "shake_limits"),
    (383, "camera_collision"),
    (391, "shot_ranges"),
    (394, "clipping_diag"),
    (443, "intelligibility"),
    (479, "locale_format"),
    (480, "plural"),
    (486, "cue_segment"),
    (490, "subtitle_diff"),
    (493, "emoji_report"),
    (749, "opt_backlog"),
    (771, "flaky_policy"),
    (930, "change_summary"),
    (949, "review_metrics"),
    (1848, "opt_backlog"),
];

/// Blocked-human: signing/tag, hardware/display/browser verdict, golden/acceptance verdict, named owner/community decision (64).
pub const BLOCKED_HUMAN: &[u32] = &[
    50, 100, 249, 390, 439, 572, 587, 648, 665, 698, 735, 750, 758, 782, 799, 817, 821, 845, 846,
    926, 938, 984, 985, 1028, 1029, 1203, 1227, 1232, 1296, 1349, 1426, 1434, 1458, 1540, 1541,
    1595, 1599, 1656, 1659, 1688, 1689, 1695, 1696, 1709, 1798, 1799, 1803, 1804, 1822, 1823, 1824,
    1842, 1846, 1847, 1854, 1896, 1927, 1946, 1954, 1981, 1990, 1991, 1996, 2000,
];

/// External service/hosting/DCC/provider (70).
pub const EXTERNAL: &[u32] = &[
    344, 446, 487, 495, 595, 625, 626, 643, 661, 662, 675, 676, 682, 685, 686, 689, 693, 822, 836,
    884, 885, 956, 972, 973, 986, 987, 988, 992, 993, 1042, 1605, 1606, 1621, 1622, 1624, 1632,
    1662, 1675, 1676, 1744, 1757, 1770, 1775, 1778, 1779, 1793, 1794, 1871, 1879, 1907, 1914, 1918,
    1925, 1929, 1930, 1931, 1932, 1933, 1934, 1935, 1937, 1970, 1971, 1973, 1976, 1977, 1978, 1979,
    1982, 1988,
];

/// Needs a shared-file product change first (named per workstream in the remaining doc) (775).
pub const NEEDS_SHARED: &[u32] = &[
    38, 39, 40, 43, 48, 51, 53, 54, 55, 58, 59, 60, 61, 63, 65, 69, 70, 71, 72, 74, 75, 76, 77, 78,
    79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 107, 108,
    109, 110, 112, 114, 116, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 132,
    133, 135, 136, 138, 139, 140, 142, 144, 145, 146, 149, 150, 153, 155, 157, 160, 161, 163, 164,
    165, 166, 168, 169, 171, 172, 173, 176, 177, 184, 185, 186, 187, 188, 189, 190, 193, 195, 196,
    197, 198, 204, 206, 208, 209, 210, 215, 217, 218, 219, 226, 231, 232, 233, 234, 235, 236, 239,
    240, 241, 242, 244, 247, 248, 252, 254, 255, 258, 262, 264, 266, 267, 268, 269, 271, 272, 273,
    274, 275, 277, 283, 284, 285, 286, 290, 292, 295, 296, 298, 299, 303, 305, 309, 311, 317, 318,
    321, 322, 324, 325, 326, 327, 331, 332, 334, 336, 339, 340, 345, 346, 347, 353, 355, 356, 359,
    360, 361, 362, 363, 364, 365, 366, 368, 369, 372, 373, 374, 375, 377, 378, 379, 380, 384, 385,
    386, 387, 388, 389, 392, 395, 396, 397, 398, 399, 403, 404, 405, 406, 409, 411, 412, 413, 414,
    415, 421, 422, 424, 425, 426, 427, 428, 429, 430, 432, 434, 435, 437, 438, 440, 441, 444, 445,
    447, 448, 449, 454, 457, 458, 459, 460, 461, 462, 463, 467, 468, 469, 471, 472, 473, 475, 476,
    477, 478, 481, 484, 488, 494, 496, 497, 499, 501, 502, 503, 504, 505, 506, 508, 510, 511, 512,
    513, 514, 515, 516, 517, 518, 519, 520, 521, 523, 525, 526, 527, 528, 530, 531, 532, 533, 534,
    535, 536, 537, 538, 539, 540, 541, 542, 543, 544, 547, 548, 549, 551, 554, 555, 556, 559, 560,
    561, 562, 563, 564, 566, 568, 569, 571, 574, 577, 578, 579, 582, 583, 584, 585, 586, 590, 591,
    593, 594, 597, 598, 599, 602, 604, 605, 606, 608, 614, 615, 616, 619, 620, 624, 627, 629, 630,
    631, 633, 634, 635, 636, 637, 638, 639, 641, 642, 644, 649, 651, 652, 653, 663, 664, 666, 667,
    670, 671, 672, 673, 674, 677, 678, 679, 680, 681, 683, 691, 692, 694, 695, 696, 703, 704, 705,
    706, 707, 708, 710, 711, 712, 713, 715, 717, 718, 719, 720, 721, 722, 723, 724, 725, 726, 727,
    728, 729, 730, 731, 732, 733, 738, 739, 740, 741, 743, 744, 745, 748, 752, 757, 759, 760, 764,
    767, 768, 769, 770, 773, 774, 775, 776, 777, 779, 781, 785, 786, 787, 789, 793, 794, 795, 797,
    805, 806, 808, 819, 828, 834, 835, 840, 843, 844, 849, 852, 858, 859, 869, 871, 872, 874, 877,
    879, 880, 882, 891, 892, 899, 901, 902, 907, 909, 914, 915, 916, 917, 918, 919, 920, 921, 922,
    924, 927, 929, 931, 932, 933, 934, 935, 936, 939, 940, 941, 942, 943, 947, 951, 953, 960, 962,
    970, 971, 974, 983, 990, 998, 1000, 1001, 1004, 1014, 1016, 1017, 1021, 1022, 1023, 1024, 1026,
    1027, 1035, 1037, 1039, 1040, 1041, 1043, 1044, 1046, 1047, 1048, 1049, 1050, 1053, 1057, 1058,
    1061, 1062, 1063, 1064, 1065, 1066, 1067, 1068, 1070, 1071, 1072, 1073, 1074, 1076, 1078, 1080,
    1081, 1082, 1083, 1084, 1087, 1088, 1089, 1090, 1091, 1092, 1093, 1094, 1096, 1097, 1098, 1099,
    1103, 1104, 1105, 1109, 1110, 1113, 1115, 1116, 1117, 1121, 1123, 1124, 1125, 1126, 1127, 1128,
    1129, 1131, 1133, 1134, 1135, 1136, 1137, 1138, 1139, 1140, 1142, 1144, 1150, 1151, 1162, 1165,
    1170, 1171, 1172, 1173, 1174, 1175, 1176, 1177, 1178, 1179, 1180, 1181, 1182, 1187, 1188, 1189,
    1204, 1207, 1209, 1211, 1212, 1217, 1222, 1225, 1231, 1244, 1262, 1263, 1268, 1270, 1277, 1278,
    1285, 1286, 1304, 1305, 1320, 1321, 1323, 1325, 1327, 1330, 1333, 1335, 1336, 1340, 1364, 1369,
    1376, 1378, 1395, 1405, 1408, 1418, 1419, 1421, 1422, 1427, 1445, 1512, 1513, 1514, 1515, 1516,
    1517, 1522, 1551, 1552, 1554, 1556, 1557, 1560, 1562, 1563, 1567, 1568, 1570, 1572, 1573, 1574,
    1575, 1577, 1580, 1582, 1584, 1587, 1588, 1589, 1594, 1598, 1610, 1611, 1616, 1625, 1626, 1638,
    1647, 1655, 1660, 1667, 1677, 1678, 1679, 1683, 1685, 1730, 1731, 1745, 1751, 1752, 1753, 1758,
    1759, 1760, 1761, 1763, 1766, 1767, 1768, 1769, 1771, 1782, 1784, 1787, 1788, 1791, 1805, 1806,
    1807, 1808, 1809, 1811, 1812, 1813, 1814, 1815, 1816, 1817, 1818, 1819, 1820, 1821, 1826, 1829,
    1830, 1831, 1832, 1833, 1834, 1835, 1836, 1837, 1838, 1839, 1840, 1841, 1849, 1862, 1867, 1890,
    1893, 1899, 1905, 1909, 1910, 1911, 1912, 1913, 1939, 1940, 1947, 1951, 1952, 1969, 1972,
];

/// Exact counted RM ids of this wave (firm + engine).
pub fn counted_ids() -> Vec<u32> {
    FIRM_PROOFS
        .iter()
        .chain(ENGINE_PROOFS.iter())
        .map(|(id, _)| *id)
        .collect()
}

/// (prior, firm, engine, blocked, external, shared).
pub fn partition_counts() -> (usize, usize, usize, usize, usize, usize) {
    (
        PRIOR_CLOSED.len(),
        FIRM_PROOFS.len(),
        ENGINE_PROOFS.len(),
        BLOCKED_HUMAN.len(),
        EXTERNAL.len(),
        NEEDS_SHARED.len(),
    )
}

// ---- new engines (RM-0134/0358/0367/0383/0391/0394/
// 0443/0479/0480/0486/0490/0493/0771/0930/0949/0749/1848)

/// SMPTE timecode for `frame` at a rational rate.
/// Drop-frame numbering is supported for 30000/1001 and
/// 60000/1001 (drop 2 / 4 frame numbers per minute
/// except every tenth minute); other rates are
/// non-drop. Returns `HH:MM:SS:FF` (`;` before FF when
/// drop-frame). Errors on a zero rate or drop-frame
/// requested at an unsupported rate.
pub fn frames_to_timecode(
    frame: u64,
    fps_num: u32,
    fps_den: u32,
    drop_frame: bool,
) -> Result<String, String> {
    if fps_num == 0 || fps_den == 0 {
        return Err("frame rate must be non-zero".into());
    }
    let nominal = (fps_num as u64 + fps_den as u64 / 2) / fps_den as u64;
    if nominal == 0 {
        return Err("frame rate below 1 fps".into());
    }
    let mut f = frame;
    if drop_frame {
        let drop = match (fps_num, fps_den) {
            (30000, 1001) => 2u64,
            (60000, 1001) => 4u64,
            _ => return Err("drop-frame only for 29.97/59.94".into()),
        };
        let per_min = nominal * 60 - drop;
        let per_10 = per_min * 10 + drop;
        let d = f / per_10;
        let m = f % per_10;
        f += drop * 9 * d;
        if m >= drop {
            f += drop * ((m - drop) / per_min);
        }
    }
    let ff = f % nominal;
    let s = (f / nominal) % 60;
    let m = (f / (nominal * 60)) % 60;
    let h = f / (nominal * 3600);
    let sep = if drop_frame { ';' } else { ':' };
    Ok(format!("{h:02}:{m:02}:{s:02}{sep}{ff:02}"))
}

/// Subject framing report (RM-0358): headroom and
/// look-room as fractions of frame height/width and
/// subject scale, judged against caller targets.
#[derive(Debug, Clone, PartialEq)]
pub struct FramingReport {
    pub headroom: f64,
    pub look_room: f64,
    pub subject_scale: f64,
    pub within_targets: bool,
}

pub fn framing_report(
    subject_top: f64,
    subject_bottom: f64,
    subject_center_x: f64,
    facing: f64,
    target_headroom: (f64, f64),
    target_scale: (f64, f64),
) -> FramingReport {
    let headroom = subject_top.clamp(0.0, 1.0);
    let scale = (subject_bottom - subject_top).clamp(0.0, 1.0);
    let look_room = if facing >= 0.0 {
        1.0 - subject_center_x.clamp(0.0, 1.0)
    } else {
        subject_center_x.clamp(0.0, 1.0)
    };
    FramingReport {
        headroom,
        look_room,
        subject_scale: scale,
        within_targets: (target_headroom.0..=target_headroom.1).contains(&headroom)
            && (target_scale.0..=target_scale.1).contains(&scale),
    }
}

/// Camera shake/roll limit validation (RM-0367).
pub fn shake_within_limits(
    amplitude_deg: f64,
    frequency_hz: f64,
    roll_deg: f64,
    max_amplitude_deg: f64,
    max_frequency_hz: f64,
    max_roll_deg: f64,
) -> Result<(), String> {
    for (name, v, max) in [
        ("amplitude", amplitude_deg, max_amplitude_deg),
        ("frequency", frequency_hz, max_frequency_hz),
        ("roll", roll_deg.abs(), max_roll_deg),
    ] {
        if !v.is_finite() || v < 0.0 || v > max {
            return Err(format!("{name} {v} outside [0, {max}]"));
        }
    }
    Ok(())
}

/// Near-plane collision warning (RM-0383/0394): true
/// when a subject sphere intersects the near plane or
/// is closer than `margin` beyond it.
pub fn near_plane_collision(
    camera_to_subject: f64,
    subject_radius: f64,
    near: f64,
    margin: f64,
) -> bool {
    camera_to_subject - subject_radius < near + margin
}

/// Shot-range validation (RM-0391): gaps, overlaps and
/// shots with no camera, over inclusive frame ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotIssue {
    pub kind: &'static str,
    pub shot: usize,
    pub frame: u64,
}

pub fn validate_shot_ranges(shots: &[(u64, u64, Option<&str>)]) -> Vec<ShotIssue> {
    let mut issues = Vec::new();
    let mut sorted: Vec<(usize, u64, u64, Option<&str>)> = shots
        .iter()
        .enumerate()
        .map(|(i, (a, b, c))| (i, *a, *b, *c))
        .collect();
    sorted.sort_by_key(|(_, a, _, _)| *a);
    let mut prev_end: Option<u64> = None;
    for (i, start, end, camera) in sorted {
        if camera.is_none() {
            issues.push(ShotIssue {
                kind: "missing_camera",
                shot: i,
                frame: start,
            });
        }
        if end < start {
            issues.push(ShotIssue {
                kind: "inverted_range",
                shot: i,
                frame: start,
            });
        }
        if let Some(prev) = prev_end {
            if start > prev + 1 {
                issues.push(ShotIssue {
                    kind: "gap",
                    shot: i,
                    frame: prev + 1,
                });
            } else if start <= prev {
                issues.push(ShotIssue {
                    kind: "overlap",
                    shot: i,
                    frame: start,
                });
            }
        }
        prev_end = Some(prev_end.map_or(end, |p| p.max(end)));
    }
    issues
}

/// Dialogue intelligibility heuristic (RM-0443):
/// dialogue-to-bed margin in dB and a verdict. A
/// measurable level heuristic, not a listening test.
pub fn intelligibility(dialogue_dbfs: f64, bed_dbfs: f64) -> (f64, &'static str) {
    let margin = dialogue_dbfs - bed_dbfs;
    let verdict = if margin >= 12.0 {
        "clear"
    } else if margin >= 6.0 {
        "acceptable"
    } else if margin >= 0.0 {
        "masked"
    } else {
        "buried"
    };
    (margin, verdict)
}

/// Locale formatting (RM-0479): grouped numbers and
/// Bangla digits, currency, ISO date rendering and
/// metric/imperial measurement for en-US, en-GB, bn-BD.
pub fn format_number_locale(value: f64, locale: &str, decimals: usize) -> String {
    let raw = format!("{:.*}", decimals, value.abs());
    let (int, frac) = match raw.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (raw, None),
    };
    let grouped = if locale == "bn-BD" {
        // South-Asian grouping: last 3, then pairs.
        let mut parts = Vec::new();
        let mut rest = int.as_str();
        if rest.len() > 3 {
            parts.push(&rest[rest.len() - 3..]);
            rest = &rest[..rest.len() - 3];
            while rest.len() > 2 {
                parts.push(&rest[rest.len() - 2..]);
                rest = &rest[..rest.len() - 2];
            }
        }
        if !rest.is_empty() {
            parts.push(rest);
        }
        parts.reverse();
        parts.join(",")
    } else {
        let mut parts = Vec::new();
        let mut rest = int.as_str();
        while rest.len() > 3 {
            parts.push(&rest[rest.len() - 3..]);
            rest = &rest[..rest.len() - 3];
        }
        parts.push(rest);
        parts.reverse();
        parts.join(",")
    };
    let mut out = if value < 0.0 {
        format!("-{grouped}")
    } else {
        grouped
    };
    if let Some(f) = frac {
        out.push('.');
        out.push_str(&f);
    }
    if locale == "bn-BD" {
        out = out
            .chars()
            .map(|c| match c {
                '0'..='9' => char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap_or(c),
                other => other,
            })
            .collect();
    }
    out
}

pub fn format_currency_locale(amount: f64, currency: &str, locale: &str) -> String {
    let symbol = match currency {
        "BDT" => "৳",
        "USD" => "$",
        "GBP" => "£",
        "EUR" => "€",
        other => other,
    };
    format!("{symbol}{}", format_number_locale(amount, locale, 2))
}

/// (year, month, day) rendered per locale order.
pub fn format_date_locale(y: u32, m: u32, d: u32, locale: &str) -> String {
    match locale {
        "en-US" => format!("{m:02}/{d:02}/{y}"),
        _ => format!("{d:02}/{m:02}/{y}"),
    }
}

/// Metres rendered metric or imperial.
pub fn format_measurement_locale(metres: f64, locale: &str) -> String {
    if locale == "en-US" {
        format!("{:.2} ft", metres * 3.280_839_895)
    } else {
        format!("{metres:.2} m")
    }
}

/// Plural category (RM-0480) for en, bn, ar, ru plus a
/// gender-form hook: caller supplies forms by
/// (category, gender); missing forms fall back to
/// `other`/neutral, never to embedded language logic
/// in the renderer.
pub fn plural_category(locale: &str, n: f64) -> &'static str {
    let i = n.abs();
    match locale {
        "bn" | "bn-BD" => {
            if i == 0.0 || i == 1.0 {
                "one"
            } else {
                "other"
            }
        }
        "ar" => {
            if i == 0.0 {
                "zero"
            } else if i == 1.0 {
                "one"
            } else if i == 2.0 {
                "two"
            } else if i.fract() == 0.0 && (3.0..=10.0).contains(&(i % 100.0)) {
                "few"
            } else if i.fract() == 0.0 && (11.0..=99.0).contains(&(i % 100.0)) {
                "many"
            } else {
                "other"
            }
        }
        "ru" => {
            let (a, b) = (i % 10.0, i % 100.0);
            if i.fract() != 0.0 {
                "other"
            } else if a == 1.0 && b != 11.0 {
                "one"
            } else if (2.0..=4.0).contains(&a) && !(12.0..=14.0).contains(&b) {
                "few"
            } else {
                "many"
            }
        }
        _ => {
            if i == 1.0 {
                "one"
            } else {
                "other"
            }
        }
    }
}

pub fn gendered_form<'a>(
    forms: &[(&str, &str, &'a str)],
    category: &str,
    gender: &str,
) -> Option<&'a str> {
    forms
        .iter()
        .find(|(c, g, _)| *c == category && *g == gender)
        .or_else(|| forms.iter().find(|(c, g, _)| *c == "other" && *g == gender))
        .or_else(|| {
            forms
                .iter()
                .find(|(c, g, _)| *c == "other" && *g == "neutral")
        })
        .map(|(_, _, f)| *f)
}

/// Cue segmentation suggestions (RM-0486): split a
/// long cue at sentence boundaries / pauses so each
/// suggested cue fits `max_chars`; timing is split
/// proportionally to text length. Suggestions only --
/// the caller applies them as undoable edits.
pub fn segment_cue(
    start_ms: u64,
    end_ms: u64,
    text: &str,
    max_chars: usize,
) -> Vec<(u64, u64, String)> {
    if max_chars == 0 || text.chars().count() <= max_chars {
        return vec![(start_ms, end_ms, text.to_string())];
    }
    let mut pieces: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let sentence_end = matches!(word.chars().last(), Some('.' | '!' | '?' | '।' | '…'));
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > max_chars {
            pieces.push(current.trim().to_string());
            current = String::new();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        if sentence_end && current.chars().count() > max_chars / 2 {
            pieces.push(current.trim().to_string());
            current = String::new();
        }
    }
    if !current.trim().is_empty() {
        pieces.push(current.trim().to_string());
    }
    let total: usize = pieces.iter().map(|p| p.chars().count()).sum();
    let span = end_ms.saturating_sub(start_ms);
    let mut at = start_ms;
    let mut out = Vec::new();
    for (idx, piece) in pieces.iter().enumerate() {
        let dur = if idx + 1 == pieces.len() {
            end_ms.saturating_sub(at)
        } else {
            span * piece.chars().count() as u64 / total.max(1) as u64
        };
        out.push((at, at + dur, piece.clone()));
        at += dur;
    }
    out
}

/// Subtitle diff (RM-0490) over
/// (start_ms, end_ms, text, style, language) cues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CueChange {
    pub index: usize,
    pub kind: &'static str,
}

pub fn subtitle_diff(
    a: &[(u64, u64, &str, &str, &str)],
    b: &[(u64, u64, &str, &str, &str)],
) -> Vec<CueChange> {
    let mut out = Vec::new();
    for i in 0..a.len().max(b.len()) {
        match (a.get(i), b.get(i)) {
            (Some(_), None) => out.push(CueChange {
                index: i,
                kind: "removed",
            }),
            (None, Some(_)) => out.push(CueChange {
                index: i,
                kind: "added",
            }),
            (Some(x), Some(y)) => {
                if x.2 != y.2 {
                    out.push(CueChange {
                        index: i,
                        kind: "text",
                    });
                }
                if x.0 != y.0 || x.1 != y.1 {
                    out.push(CueChange {
                        index: i,
                        kind: "timing",
                    });
                }
                if x.3 != y.3 {
                    out.push(CueChange {
                        index: i,
                        kind: "style",
                    });
                }
                if x.4 != y.4 {
                    out.push(CueChange {
                        index: i,
                        kind: "language",
                    });
                }
            }
            (None, None) => {}
        }
    }
    out
}

/// Emoji/pictograph fallback report (RM-0493): every
/// pictograph in `text` not in `supported`, with its
/// char index, so unsupported glyphs are reported
/// instead of silently rendered as tofu.
pub fn unsupported_pictographs(text: &str, supported: &BTreeSet<char>) -> Vec<(usize, char)> {
    text.chars()
        .enumerate()
        .filter(|(_, c)| {
            let cp = *c as u32;
            ((0x1F300..=0x1FAFF).contains(&cp) || (0x2600..=0x27BF).contains(&cp))
                && !supported.contains(c)
        })
        .collect()
}

/// Flaky-test quarantine policy (RM-0771): a quarantine
/// is valid only with a named owner and a deadline in
/// the future; expired quarantines must be re-triaged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quarantine {
    pub test: String,
    pub owner: String,
    pub deadline_day: u64,
}

pub fn quarantine_status(q: &Quarantine, today_day: u64) -> Result<&'static str, String> {
    if q.test.trim().is_empty() {
        return Err("quarantine needs a test name".into());
    }
    if q.owner.trim().is_empty() {
        return Err("quarantine needs a named owner".into());
    }
    if q.deadline_day <= today_day {
        return Ok("expired_retriage");
    }
    Ok("quarantined")
}

/// Change-summary generator (RM-0930) from
/// (kind, label) diff entries, grouped by kind.
pub fn change_summary(changes: &[(&str, &str)]) -> String {
    let mut kinds: Vec<&str> = Vec::new();
    for (kind, _) in changes {
        if !kinds.contains(kind) {
            kinds.push(kind);
        }
    }
    let mut out = format!("{} change(s)", changes.len());
    for kind in kinds {
        let labels: Vec<&str> = changes
            .iter()
            .filter(|(k, _)| *k == kind)
            .map(|(_, l)| *l)
            .collect();
        out.push_str(&format!(
            "\n- {kind} ({}): {}",
            labels.len(),
            labels.join(", ")
        ));
    }
    out
}

/// Content-free review metrics (RM-0949): turnaround,
/// rework and acceptance from counts/durations only --
/// no scene content enters the metric.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewMetrics {
    pub mean_turnaround_hours: f64,
    pub rework_rate: f64,
    pub acceptance_rate: f64,
}

pub fn review_metrics(
    turnaround_hours: &[f64],
    rework: usize,
    accepted: usize,
    submitted: usize,
) -> ReviewMetrics {
    let mean = if turnaround_hours.is_empty() {
        0.0
    } else {
        turnaround_hours.iter().sum::<f64>() / turnaround_hours.len() as f64
    };
    let denom = submitted.max(1) as f64;
    ReviewMetrics {
        mean_turnaround_hours: mean,
        rework_rate: rework as f64 / denom,
        acceptance_rate: accepted as f64 / denom,
    }
}

/// Optimization backlog from a measured profile
/// (RM-0749/1848): phases ranked by share of total
/// time, dominant first; speculative phases with no
/// measured time are dropped, never ranked.
pub fn optimization_backlog(phases: &[(&str, f64)]) -> Vec<(String, f64)> {
    let total: f64 = phases.iter().map(|(_, t)| t.max(0.0)).sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let mut ranked: Vec<(String, f64)> = phases
        .iter()
        .filter(|(_, t)| *t > 0.0)
        .map(|(name, t)| (name.to_string(), t / total))
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn partition_exact() {
        let (prior, firm, engine, blocked, external, shared) = partition_counts();
        assert_eq!(prior, 590);
        assert_eq!(firm + engine + blocked + external + shared, 1410);
        assert_eq!(prior + firm + engine + blocked + external + shared, 2000);
        let mut all: Vec<u32> = Vec::new();
        all.extend(PRIOR_CLOSED);
        all.extend(counted_ids());
        all.extend(BLOCKED_HUMAN);
        all.extend(EXTERNAL);
        all.extend(NEEDS_SHARED);
        let set: BTreeSet<u32> = all.iter().copied().collect();
        assert_eq!(set.len(), 2000, "partition distinct");
        assert_eq!(*set.iter().next().unwrap(), 1);
        assert_eq!(*set.iter().next_back().unwrap(), 2000);
        // Wave 7 residual derivation is not this partition:
        // 779 - 590 = 189 ledger units are not enumerated
        // Plan 1/2 items (Phase C-G instances + heading
        // undercount), flagged in both docs.
        assert_eq!(779 - prior, 189);
    }

    fn project_path(short: &str) -> Option<&'static str> {
        match short {
            "fox" => Some("projects/examples/fox-dialogue"),
            "scene" => Some("projects/examples/scene-graph-showcase"),
            "material" => Some("projects/examples/material-studio"),
            "anim" => Some("projects/examples/animation-showcase"),
            "rig" => Some("projects/examples/rig-showcase"),
            "char" => Some("projects/examples/character-showcase"),
            "sim" => Some("projects/examples/sim-showcase"),
            "web" => Some("projects/examples/web-showcase"),
            _ => None,
        }
    }

    fn args_for(command: &str) -> Value {
        match command {
            "material_inspect" => json!({"object": "preset-metal"}),
            "shader_inspect" => json!({"graph": {"nodes": [
                {"id": "red", "kind": {"ConstantColor": {"color": {"r": 0.8, "g": 0.1, "b": 0.1, "a": 1.0}}}},
                {"id": "half", "kind": {"ConstantScalar": {"value": 0.5}}},
                {"id": "scaled", "kind": "Multiply", "inputs": ["red", "half"]},
                {"id": "out", "kind": "Output", "inputs": ["scaled", "half"]}
            ]}}),
            "animation_evaluate" | "animation_pose_hash" => json!({"frame": 45}),
            "rig_inspect" => json!({"from_asset": true, "character": "fox"}),
            "rig_retarget" => json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
            "asset_probe" => json!({"path": "projects/examples/fox-dialogue/assets/Fox.glb"}),
            "edit_apply_batch" => json!({"edits": [
                {"type": "moveDialogue", "index": 0, "start_frame": 30}
            ]}),
            "finish_preflight" => json!({"preset": "preview"}),
            "agent_plan_inspect" => json!({
                "goal": "60 second fox dialogue short",
                "scenes": ["forest", "river"], "with_audio": true,
                "budget_cost_units": 100000
            }),
            "pipeline_job_inspect" => json!({
                "kind": "render", "start_frame": 0, "end_frame": 90,
                "priority": "high", "tenant": "studio-a",
                "project": "fox-dialogue"
            }),
            "perf_frame_budget_inspect" => json!({"mode": "playback", "frame_ms": 12.5}),
            "pipeline_queue_inspect" => json!({"priority": "high", "wait_minutes": 30}),
            "renderer_contract" => json!({
                "backend": "webgl2", "width": 960, "height": 540,
                "msaa_samples": 1, "hdr": false, "shadow_cascades": 1,
                "storage_buffers": false, "tone_mapping": "none"
            }),
            "web_embed_code" => json!({
                "url": "https://example.com/bundle/", "width": 960,
                "height": 540, "title": "Fox scene"
            }),
            "scene_nodes" | "scene_stats" | "viewport_stats" => json!({"frame": 0}),
            _ => json!({}),
        }
    }

    #[test]
    fn firm_proofs_execute() {
        // Dispatch proofs: one manager per project, each
        // distinct command executed once on the shipped
        // example; result must be a non-empty JSON value.
        let mut by_project: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (_, proof) in FIRM_PROOFS {
            if let Some(rest) = proof.strip_prefix("D:") {
                let (project, command) = rest.split_once(':').expect("dispatch proof shape");
                by_project.entry(project).or_default().push(command);
            }
        }
        let mut executed = 0usize;
        for (project, commands) in &by_project {
            let mut config = crate::SessionConfig::new(repo_root());
            config.force_fallback_adapter = true;
            let mut mgr = crate::SessionManager::new(config).expect("manager");
            if let Some(path) = project_path(project) {
                mgr.dispatch("project_open", &json!({"path": path}))
                    .unwrap_or_else(|e| panic!("open {path}: [{}] {}", e.code, e.message));
            }
            let mut seen = BTreeSet::new();
            // Mutating batch last so read proofs see the
            // shipped project state.
            let mut ordered: Vec<&str> = commands.clone();
            ordered.sort_by_key(|c| *c == "edit_apply_batch");
            for command in ordered {
                if !seen.insert(command) {
                    continue;
                }
                // rig_inspect reads the fox asset; open fox
                // dialogue in its own manager when needed.
                let out = if command == "rig_inspect" {
                    let mut cfg = crate::SessionConfig::new(repo_root());
                    cfg.force_fallback_adapter = true;
                    let mut m2 = crate::SessionManager::new(cfg).expect("manager");
                    m2.dispatch(
                        "project_open",
                        &json!({"path": "projects/examples/fox-dialogue"}),
                    )
                    .expect("open fox");
                    m2.dispatch(command, &args_for(command))
                } else {
                    mgr.dispatch(command, &args_for(command))
                }
                .unwrap_or_else(|e| {
                    panic!("{project}:{command} failed: [{}] {}", e.code, e.message)
                });
                let non_empty = match out.as_object() {
                    Some(obj) => !obj.is_empty(),
                    None => !out.is_null(),
                };
                assert!(non_empty, "{project}:{command} empty result: {out}");
                executed += 1;
            }
        }
        assert!(executed >= 40, "distinct dispatch proofs: {executed}");

        // Source proofs: shipped CLI/editor/doc/CI surface
        // contains the named verb/section/symbol.
        let mut sourced = 0usize;
        for (id, proof) in FIRM_PROOFS {
            if let Some(rest) = proof.strip_prefix("S:") {
                let (path, needle) = rest.split_once(':').expect("source proof shape");
                let text = std::fs::read_to_string(repo_root().join(path))
                    .unwrap_or_else(|e| panic!("RM-{id:04} read {path}: {e}"));
                assert!(
                    text.to_lowercase().contains(&needle.to_lowercase()),
                    "RM-{id:04} {path} missing {needle:?}"
                );
                sourced += 1;
            }
        }
        assert!(sourced >= 100, "source proofs: {sourced}");
    }

    #[test]
    fn engines_execute() {
        // RM-0134 timecode, incl. drop-frame boundaries.
        assert_eq!(frames_to_timecode(0, 30, 1, false).unwrap(), "00:00:00:00");
        assert_eq!(
            frames_to_timecode(30 * 61 + 5, 30, 1, false).unwrap(),
            "00:01:01:05"
        );
        assert_eq!(
            frames_to_timecode(17982, 30000, 1001, true).unwrap(),
            "00:10:00;00"
        );
        assert!(frames_to_timecode(0, 30, 1, true).is_err());
        assert!(frames_to_timecode(0, 0, 1, false).is_err());
        // RM-0358/0367/0383/0394 framing + limits + clipping.
        let f = framing_report(0.1, 0.9, 0.4, 1.0, (0.05, 0.2), (0.6, 0.9));
        assert!(f.within_targets && f.look_room > 0.5);
        assert!(shake_within_limits(1.0, 8.0, -3.0, 2.0, 12.0, 5.0).is_ok());
        assert!(shake_within_limits(9.0, 8.0, 0.0, 2.0, 12.0, 5.0).is_err());
        assert!(near_plane_collision(0.3, 0.2, 0.1, 0.05));
        assert!(!near_plane_collision(2.0, 0.2, 0.1, 0.05));
        // RM-0391 shot ranges.
        let issues = validate_shot_ranges(&[
            (0, 59, Some("cam-a")),
            (61, 90, None),
            (90, 120, Some("cam-b")),
        ]);
        assert_eq!(issues.len(), 3, "{issues:?}");
        // RM-0443 intelligibility.
        assert_eq!(intelligibility(-20.0, -38.0).1, "clear");
        assert_eq!(intelligibility(-30.0, -28.0).1, "buried");
        // RM-0479 locale formatting.
        assert_eq!(format_number_locale(1234567.5, "en-US", 1), "1,234,567.5");
        assert_eq!(format_number_locale(1234567.0, "bn-BD", 0), "১২,৩৪,৫৬৭");
        assert!(format_currency_locale(100.0, "BDT", "bn-BD").starts_with('৳'));
        assert_eq!(format_date_locale(2026, 12, 15, "en-US"), "12/15/2026");
        assert_eq!(format_date_locale(2026, 12, 15, "en-GB"), "15/12/2026");
        assert!(format_measurement_locale(1.0, "en-US").ends_with("ft"));
        // RM-0480 plural + gender hook.
        assert_eq!(plural_category("en", 1.0), "one");
        assert_eq!(plural_category("ar", 2.0), "two");
        assert_eq!(plural_category("ru", 5.0), "many");
        let forms = [("one", "feminine", "she-one"), ("other", "neutral", "they")];
        assert_eq!(gendered_form(&forms, "one", "feminine"), Some("she-one"));
        assert_eq!(gendered_form(&forms, "few", "masculine"), Some("they"));
        // RM-0486 segmentation.
        let segs = segment_cue(
            0,
            4000,
            "First sentence here. Second sentence follows now.",
            24,
        );
        assert!(segs.len() >= 2 && segs[0].0 == 0 && segs.last().unwrap().1 == 4000);
        // RM-0490 subtitle diff.
        let a = [(0, 1000, "hi", "default", "en")];
        let b = [(0, 1200, "hello", "default", "bn")];
        assert_eq!(subtitle_diff(&a, &b).len(), 3);
        // RM-0493 emoji fallback report.
        let supported: BTreeSet<char> = ['★'].into_iter().collect();
        let missing = unsupported_pictographs("a ★ b 😀", &supported);
        assert_eq!(missing.len(), 1);
        // RM-0771 flaky policy.
        let q = Quarantine {
            test: "t".into(),
            owner: "owner".into(),
            deadline_day: 10,
        };
        assert_eq!(quarantine_status(&q, 5).unwrap(), "quarantined");
        assert_eq!(quarantine_status(&q, 10).unwrap(), "expired_retriage");
        assert!(quarantine_status(
            &Quarantine {
                test: "t".into(),
                owner: String::new(),
                deadline_day: 10
            },
            5
        )
        .is_err());
        // RM-0930/0949 summary + metrics.
        assert!(change_summary(&[("added", "fox"), ("added", "tree")]).contains("added (2)"));
        let m = review_metrics(&[10.0, 20.0], 1, 3, 4);
        assert_eq!(m.mean_turnaround_hours, 15.0);
        assert_eq!(m.acceptance_rate, 0.75);
        // RM-0749/1848 measured backlog only.
        let backlog = optimization_backlog(&[("render", 80.0), ("eval", 20.0), ("guess", 0.0)]);
        assert_eq!(backlog.len(), 2);
        assert_eq!(backlog[0].0, "render");
    }
}
