import { describe, expect, it } from "vitest";
import {
  boneTreeRows,
  detectRole,
  facialValueAt,
  filterBones,
  ikTargetAt,
  ikWeightAt,
  normalizeRig,
  poseBlendWeightAt,
  rigSummary,
  weightColor,
  type Rig,
} from "./rig";

function bone(id: string, parent: string | null, role = "") {
  return {
    id,
    name: id,
    parent,
    rest_translation: [0, 1, 0] as [number, number, number],
    rest_rotation: [0, 0, 0, 1] as [number, number, number, number],
    rest_scale: [1, 1, 1] as [number, number, number],
    bind_translation: [0, 0, 0] as [number, number, number],
    bind_rotation: [0, 0, 0, 1] as [number, number, number, number],
    length: 1,
    role,
    rotation_order: "Xyz" as const,
  };
}

const rig: Rig = normalizeRig({
  id: "fox-rig",
  name: "Fox rig",
  character: "fox",
  profile: "quadruped",
  bones: [
    bone("_rootJoint", null, "root"),
    bone("b_Hip_01", "_rootJoint", "hips"),
    bone("b_Spine01_02", "b_Hip_01", "spine"),
    bone("b_Head_05", "b_Spine01_02", "head"),
    bone("b_LeftLeg01_015", "b_Hip_01", "left_upper_leg"),
    bone("b_LeftLeg02_016", "b_LeftLeg01_015", "left_lower_leg"),
    bone("b_LeftFoot01_017", "b_LeftLeg02_016", "left_foot"),
  ],
  ik_chains: [
    {
      id: "plant",
      kind: "FootPlant",
      bones: ["b_LeftLeg01_015", "b_LeftLeg02_016", "b_LeftFoot01_017"],
      target: [10, 99, 5],
      target_keys: [
        { frame: 0, position: [10, 99, 5] },
        { frame: 30, position: [20, 99, 5] },
      ],
      weight: 1,
      weight_keys: [
        { frame: 0, value: 0 },
        { frame: 30, value: 1 },
      ],
      stretch_limit: 1,
      iterations: 16,
      ground_height: 32,
      ground_normal: [0, 1, 0],
      foot_offset: 0.5,
    },
  ],
  poses: [{ id: "alert", name: "Alert", bones: [] }],
  pose_blends: [
    {
      id: "b1",
      pose: "alert",
      start_frame: 10,
      duration_frames: 100,
      weight: 0.8,
      mode: "Replace",
    },
  ],
  facial_channels: [
    {
      name: "jaw_open",
      kind: "jaw",
      min: 0,
      max: 1,
      default_value: 0,
      keys: [
        { frame: 0, value: 0 },
        { frame: 30, value: 1 },
      ],
      bone_axis: [1, 0, 0],
      bone_range_deg: 30,
    },
  ],
});

describe("rig editor mirror", () => {
  it("builds a depth-first bone tree", () => {
    const rows = boneTreeRows(rig);
    expect(rows.map((row) => row.bone.id)).toEqual([
      "_rootJoint",
      "b_Hip_01",
      "b_Spine01_02",
      "b_Head_05",
      "b_LeftLeg01_015",
      "b_LeftLeg02_016",
      "b_LeftFoot01_017",
    ]);
    expect(rows[3].depth).toBe(3);
    expect(filterBones(rows, "leg").length).toBe(2);
    expect(filterBones(rows, "head")[0].bone.id).toBe("b_Head_05");
  });

  it("detects roles across conventions", () => {
    expect(detectRole("b_LeftForeArm_010")).toBe("left_forearm");
    expect(detectRole("b_LeftLeg01_015")).toBe("left_upper_leg");
    expect(detectRole("mixamorig:RightHand")).toBe("right_hand");
    expect(detectRole("b_Tail02_013")).toBe("tail");
  });

  it("samples IK target/weight with foot planting", () => {
    const chain = rig.ik_chains![0];
    expect(ikTargetAt(chain, 0)).toEqual([10, 32.5, 5]);
    expect(ikTargetAt(chain, 30)).toEqual([20, 32.5, 5]);
    expect(ikWeightAt(chain, 15)).toBeCloseTo(0.5);
  });

  it("pose envelope and facial values", () => {
    const blend = rig.pose_blends![0];
    expect(poseBlendWeightAt(blend, 5)).toBe(0);
    expect(poseBlendWeightAt(blend, 60)).toBeCloseTo(0.8);
    expect(facialValueAt(rig.facial_channels![0], 15)).toBeCloseTo(0.5);
  });

  it("weight color ramp and summary", () => {
    expect(weightColor(0)[2]).toBeGreaterThan(0.5);
    expect(weightColor(1)[0]).toBeGreaterThan(0.9);
    const summary = rigSummary(rig);
    expect(summary.bones).toBe(7);
    expect(summary.ikChains).toBe(1);
    expect(summary.maxDepth).toBe(4);
  });
});
