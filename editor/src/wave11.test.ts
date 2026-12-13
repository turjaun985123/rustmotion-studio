import { describe, expect, it } from "vitest";
import { demoProject } from "./demoProject";
import { applyEditDemo } from "./edits";
import {
  MATERIAL_PRESET_VALUES,
  normalizeLights,
  normalizeLook,
  normalizeMaterial,
} from "./types";

describe("wave 11 material schema v2", () => {
  it("normalizes legacy materials with v2 defaults", () => {
    const material = normalizeMaterial({
      base_color: { r: 1, g: 0, b: 0, a: 1 },
      metallic: 0.5,
    });
    expect(material.schema_version).toBe(1);
    expect(material.clearcoat).toBe(0);
    expect(material.ior).toBe(1.5);
    expect(material.normal_scale).toBe(1);
    expect(material.ao_strength).toBe(1);
    expect(material.textures).toEqual({});
    expect(material.graph).toBeNull();
  });

  it("preset values carry the advanced fields", () => {
    expect(MATERIAL_PRESET_VALUES.glass.transmission).toBe(1);
    expect(MATERIAL_PRESET_VALUES["car-paint"].clearcoat).toBe(1);
    expect(MATERIAL_PRESET_VALUES.fabric.sheen).toBe(0.9);
    expect(MATERIAL_PRESET_VALUES["brushed-metal"].anisotropy).toBe(0.8);
  });

  it("setObjectMaterialFull + instance + library edits apply", () => {
    const object = demoProject.objects[0];
    const withLibrary = applyEditDemo(demoProject, {
      type: "setMaterialLibrary",
      textures: [
        { id: "checker", path: "assets/checker.png", color_space: "Srgb" },
      ],
      materials: [],
      material_instances: [
        { id: "hero", base: "preset:metal", overrides: { roughness: 0.2 } },
      ],
    });
    expect(withLibrary.textures).toHaveLength(1);
    const withInstance = applyEditDemo(withLibrary, {
      type: "setObjectMaterialInstance",
      id: object.id,
      material_instance: "hero",
    });
    expect(withInstance.objects[0].material_instance).toBe("hero");
    expect(() =>
      applyEditDemo(withLibrary, {
        type: "setObjectMaterialInstance",
        id: object.id,
        material_instance: "nope",
      }),
    ).toThrow(/material_instance_unknown/);
    const withGlass = applyEditDemo(withInstance, {
      type: "setObjectMaterialFull",
      id: object.id,
      material: {
        ...normalizeMaterial(object.material),
        ...MATERIAL_PRESET_VALUES.glass,
        schema_version: 2,
      },
      material_instance: null,
    });
    expect(withGlass.objects[0].material.transmission).toBe(1);
    expect(withGlass.objects[0].material_instance).toBeNull();
    // Unsupported combination is a typed rejection, not a clamp.
    expect(() =>
      applyEditDemo(withInstance, {
        type: "setObjectMaterialFull",
        id: object.id,
        material: {
          base_color: { r: 1, g: 1, b: 1, a: 1 },
          transmission: 1,
          alpha_mode: "Mask",
        },
        material_instance: null,
      }),
    ).toThrow(/material_unsupported_combination/);
  });
});

describe("wave 11 look/lights normalization", () => {
  it("fills post defaults that reproduce the legacy image", () => {
    const look = normalizeLook(undefined);
    expect(look.environment).toBeNull();
    expect(look.temperature).toBe(0);
    expect(look.dof.enabled).toBe(false);
    expect(look.dof.focus_distance).toBe(6);
    expect(look.ssao.samples).toBe(16);
    expect(look.debug_view).toBe("None");
    expect(look.post_stack).toEqual([]);
    expect(look.bloom.quality).toBe("Medium");
  });

  it("merges partial post settings over defaults", () => {
    const look = normalizeLook({
      environment: { preset: "Studio", show_background: true },
      dof: { enabled: true, focus_distance: 3 },
      debug_view: "Normals",
    });
    expect(look.environment?.preset).toBe("Studio");
    expect(look.dof.enabled).toBe(true);
    expect(look.dof.aperture).toBe(2.8);
    expect(look.debug_view).toBe("Normals");
  });

  it("rejects duplicate post-stack entries in demo edits", () => {
    const look = normalizeLook({
      post_stack: [{ effect: "Bloom" }, { effect: "Bloom" }],
    });
    expect(() =>
      applyEditDemo(demoProject, { type: "inScene", scene: 0, edit: { type: "setLook", look } }),
    ).toThrow(/post_stack_duplicate/);
  });

  it("normalizes area lights, units and mixer fields", () => {
    const lights = normalizeLights({
      units: "Physical",
      area: [{ id: "softbox", intensity: 3000, muted: true }],
      point: [
        {
          position: { x: 0, y: 2, z: 0 },
          color_temperature_kelvin: 3200,
          solo: true,
        },
      ],
    });
    expect(lights.units).toBe("Physical");
    expect(lights.area[0].width).toBe(1);
    expect(lights.area[0].muted).toBe(true);
    expect(lights.point[0].color_temperature_kelvin).toBe(3200);
    expect(lights.point[0].solo).toBe(true);
    expect(lights.ambient.muted).toBe(false);
  });
});
