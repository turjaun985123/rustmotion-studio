//! glTF 2.0 / GLB parser producing the `Model` types in lib.rs.
//!
//! Deliberately a focused subset, with typed `Unsupported` errors
//! for anything outside it: Draco/meshopt
//! compression, sparse accessors, alpha-blend materials, non-base
//! color textures, non-triangle primitive modes, animation weight
//! channels, and unknown required extensions. Metallic/roughness
//! factors are read but not shaded yet (diffuse-only lighting,
//! documented in docs/CHARACTER_ANIMATION.md); cameras and lights
//! inside the asset are ignored — the project owns those.

use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use crate::math::{normalize3, Mat4};
use crate::{
    invalid, unsupported, AlphaMode, Channel, ChannelPath, CharacterError, Clip, Interpolation,
    Material, Mesh, Model, Node, Primitive, Skin, TextureImage, Trs,
};

const GLB_MAGIC: u32 = 0x4654_6C67; // "glTF"
const GLB_JSON_CHUNK: u32 = 0x4E4F_534A; // "JSON"
const GLB_BIN_CHUNK: u32 = 0x004E_4942; // "BIN\0"

pub fn load(path: &Path) -> Result<Model, CharacterError> {
    let bytes = std::fs::read(path).map_err(|source| CharacterError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let base_dir = path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    if bytes.len() >= 12
        && u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) == GLB_MAGIC
    {
        let (json, bin) = parse_glb(&bytes)?;
        parse_document(&json, bin, &base_dir)
    } else {
        let text = String::from_utf8(bytes)
            .map_err(|_| invalid("model is neither GLB binary nor UTF-8 glTF JSON"))?;
        let json: Value = serde_json::from_str(&text)
            .map_err(|e| invalid(format!("cannot parse glTF JSON: {e}")))?;
        parse_document(&json, None, &base_dir)
    }
}

fn parse_glb(bytes: &[u8]) -> Result<(Value, Option<Vec<u8>>), CharacterError> {
    let read_u32 = |offset: usize| -> Result<u32, CharacterError> {
        bytes
            .get(offset..offset + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .ok_or_else(|| invalid("truncated GLB header"))
    };
    let version = read_u32(4)?;
    if version != 2 {
        return Err(unsupported(format!("GLB version {version} (only 2)")));
    }
    let declared_len = read_u32(8)? as usize;
    if declared_len > bytes.len() {
        return Err(invalid(format!(
            "GLB declares {declared_len} bytes but file has {}",
            bytes.len()
        )));
    }
    let mut json = None;
    let mut bin = None;
    let mut offset = 12usize;
    while offset + 8 <= declared_len {
        let chunk_len = read_u32(offset)? as usize;
        let chunk_type = read_u32(offset + 4)?;
        let start = offset + 8;
        let end = start
            .checked_add(chunk_len)
            .filter(|end| *end <= declared_len)
            .ok_or_else(|| invalid("GLB chunk overruns file"))?;
        match chunk_type {
            GLB_JSON_CHUNK => {
                let text = std::str::from_utf8(&bytes[start..end])
                    .map_err(|_| invalid("GLB JSON chunk is not UTF-8"))?;
                json = Some(
                    serde_json::from_str(text)
                        .map_err(|e| invalid(format!("cannot parse GLB JSON: {e}")))?,
                );
            }
            GLB_BIN_CHUNK => bin = Some(bytes[start..end].to_vec()),
            _ => {} // Unknown chunks are skipped per spec.
        }
        offset = end;
    }
    let json = json.ok_or_else(|| invalid("GLB has no JSON chunk"))?;
    Ok((json, bin))
}

// ---------- JSON helpers ----------

fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key)
}

fn as_array(value: Option<&Value>) -> &[Value] {
    value
        .and_then(|v| v.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

fn as_usize(value: Option<&Value>) -> Option<usize> {
    value.and_then(|v| v.as_u64()).map(|n| n as usize)
}

fn as_f32(value: Option<&Value>) -> Option<f32> {
    value.and_then(|v| v.as_f64()).map(|n| n as f32)
}

fn as_str(value: Option<&Value>) -> Option<&str> {
    value.and_then(|v| v.as_str())
}

fn f32_array<const N: usize>(value: Option<&Value>) -> Option<[f32; N]> {
    let array = value?.as_array()?;
    if array.len() != N {
        return None;
    }
    let mut out = [0.0f32; N];
    for (i, item) in array.iter().enumerate() {
        out[i] = item.as_f64()? as f32;
    }
    Some(out)
}

// ---------- Buffers / accessors ----------

struct Document<'a> {
    json: &'a Value,
    buffers: Vec<Vec<u8>>,
}

impl<'a> Document<'a> {
    fn buffer_view_bytes(&self, index: usize) -> Result<&[u8], CharacterError> {
        let view = as_array(get(self.json, "bufferViews"))
            .get(index)
            .ok_or_else(|| invalid(format!("bufferView {index} out of range")))?;
        let buffer_index = as_usize(get(view, "buffer"))
            .ok_or_else(|| invalid(format!("bufferView {index} has no buffer")))?;
        let buffer = self
            .buffers
            .get(buffer_index)
            .ok_or_else(|| invalid(format!("buffer {buffer_index} out of range")))?;
        let offset = as_usize(get(view, "byteOffset")).unwrap_or(0);
        let length = as_usize(get(view, "byteLength"))
            .ok_or_else(|| invalid(format!("bufferView {index} has no byteLength")))?;
        buffer
            .get(offset..offset + length)
            .ok_or_else(|| invalid(format!("bufferView {index} overruns its buffer")))
    }

    fn accessor(&self, index: usize) -> Result<&'a Value, CharacterError> {
        as_array(get(self.json, "accessors"))
            .get(index)
            .ok_or_else(|| invalid(format!("accessor {index} out of range")))
    }

    /// Read an accessor as flat f32 components, applying glTF
    /// normalized-integer conversion. Returns (components, count).
    fn accessor_f32(&self, index: usize) -> Result<(Vec<f32>, usize, usize), CharacterError> {
        let accessor = self.accessor(index)?;
        if get(accessor, "sparse").is_some() {
            return Err(unsupported(format!(
                "sparse accessor {index} (not implemented)"
            )));
        }
        let component_type = as_usize(get(accessor, "componentType"))
            .ok_or_else(|| invalid(format!("accessor {index} has no componentType")))?;
        let count = as_usize(get(accessor, "count"))
            .ok_or_else(|| invalid(format!("accessor {index} has no count")))?;
        let components = match as_str(get(accessor, "type")) {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("MAT4") => 16,
            other => {
                return Err(unsupported(format!(
                    "accessor {index} type {other:?} (only SCALAR/VEC2/VEC3/VEC4/MAT4)"
                )))
            }
        };
        let normalized = get(accessor, "normalized")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let component_size = match component_type {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            other => {
                return Err(unsupported(format!(
                    "accessor {index} componentType {other}"
                )))
            }
        };
        let element_size = component_size * components;
        let Some(view_index) = as_usize(get(accessor, "bufferView")) else {
            // No bufferView: all zeros per spec (sparse base).
            return Ok((vec![0.0; count * components], count, components));
        };
        let view = as_array(get(self.json, "bufferViews"))
            .get(view_index)
            .ok_or_else(|| invalid(format!("bufferView {view_index} out of range")))?;
        let stride = as_usize(get(view, "byteStride")).unwrap_or(element_size);
        if stride < element_size {
            return Err(invalid(format!(
                "bufferView {view_index} byteStride {stride} smaller than element {element_size}"
            )));
        }
        let bytes = self.buffer_view_bytes(view_index)?;
        let base = as_usize(get(accessor, "byteOffset")).unwrap_or(0);
        let mut out = Vec::with_capacity(count * components);
        for element in 0..count {
            let start = base + element * stride;
            for component in 0..components {
                let offset = start + component * component_size;
                let raw = bytes
                    .get(offset..offset + component_size)
                    .ok_or_else(|| invalid(format!("accessor {index} overruns its bufferView")))?;
                let value = match component_type {
                    5120 => {
                        let v = raw[0] as i8 as f32;
                        if normalized {
                            (v / 127.0).max(-1.0)
                        } else {
                            v
                        }
                    }
                    5121 => {
                        let v = raw[0] as f32;
                        if normalized {
                            v / 255.0
                        } else {
                            v
                        }
                    }
                    5122 => {
                        let v = i16::from_le_bytes([raw[0], raw[1]]) as f32;
                        if normalized {
                            (v / 32767.0).max(-1.0)
                        } else {
                            v
                        }
                    }
                    5123 => {
                        let v = u16::from_le_bytes([raw[0], raw[1]]) as f32;
                        if normalized {
                            v / 65535.0
                        } else {
                            v
                        }
                    }
                    5125 => u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as f32,
                    5126 => f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]),
                    other => return Err(unsupported(format!("accessor componentType {other}"))),
                };
                out.push(value);
            }
        }
        Ok((out, count, components))
    }

    fn accessor_vec3(&self, index: usize) -> Result<Vec<[f32; 3]>, CharacterError> {
        let (flat, count, components) = self.accessor_f32(index)?;
        if components != 3 {
            return Err(invalid(format!(
                "accessor {index} must be VEC3, has {components} components"
            )));
        }
        Ok((0..count)
            .map(|i| [flat[i * 3], flat[i * 3 + 1], flat[i * 3 + 2]])
            .collect())
    }

    fn accessor_vec2(&self, index: usize) -> Result<Vec<[f32; 2]>, CharacterError> {
        let (flat, count, components) = self.accessor_f32(index)?;
        if components != 2 {
            return Err(invalid(format!(
                "accessor {index} must be VEC2, has {components} components"
            )));
        }
        Ok((0..count).map(|i| [flat[i * 2], flat[i * 2 + 1]]).collect())
    }

    fn accessor_vec4(&self, index: usize) -> Result<Vec<[f32; 4]>, CharacterError> {
        let (flat, count, components) = self.accessor_f32(index)?;
        match components {
            4 => Ok((0..count)
                .map(|i| {
                    [
                        flat[i * 4],
                        flat[i * 4 + 1],
                        flat[i * 4 + 2],
                        flat[i * 4 + 3],
                    ]
                })
                .collect()),
            3 => Ok((0..count)
                .map(|i| [flat[i * 3], flat[i * 3 + 1], flat[i * 3 + 2], 1.0])
                .collect()),
            _ => Err(invalid(format!(
                "accessor {index} must be VEC3/VEC4, has {components} components"
            ))),
        }
    }
}

fn decode_base64(text: &str) -> Result<Vec<u8>, CharacterError> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    table[b'-' as usize] = 62;
    table[b'_' as usize] = 63;
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut accumulator: u32 = 0;
    let mut bits = 0u32;
    for byte in text.bytes() {
        if byte == b'=' || byte.is_ascii_whitespace() {
            continue;
        }
        let value = table[byte as usize];
        if value == 255 {
            return Err(invalid("invalid base64 in data URI"));
        }
        accumulator = (accumulator << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((accumulator >> bits) as u8);
        }
    }
    Ok(out)
}

/// Resolve an external resource URI: data URI, or a file relative
/// to the model directory. Absolute paths and `..` are rejected so
/// an asset cannot read outside its own folder.
fn resolve_uri(uri: &str, base_dir: &Path, what: &str) -> Result<Vec<u8>, CharacterError> {
    if let Some(rest) = uri.strip_prefix("data:") {
        let Some((_, data)) = rest.split_once(";base64,") else {
            return Err(unsupported(format!("{what} data URI without base64")));
        };
        return decode_base64(data);
    }
    let relative = Path::new(uri);
    if relative.is_absolute()
        || relative.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(invalid(format!(
            "{what} uri '{uri}' must stay inside the model directory"
        )));
    }
    let path = base_dir.join(relative);
    std::fs::read(&path).map_err(|source| CharacterError::Io {
        path: path.display().to_string(),
        source,
    })
}

// ---------- Document parsing ----------

fn parse_document(
    json: &Value,
    bin_chunk: Option<Vec<u8>>,
    base_dir: &Path,
) -> Result<Model, CharacterError> {
    let version = as_str(json.get("asset").and_then(|a| a.get("version"))).unwrap_or("");
    if !version.starts_with("2.") {
        return Err(unsupported(format!(
            "glTF asset version '{version}' (only 2.x)"
        )));
    }
    let required = as_array(get(json, "extensionsRequired"));
    if !required.is_empty() {
        let names: Vec<String> = required
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        return Err(unsupported(format!(
            "required glTF extensions: {}",
            names.join(", ")
        )));
    }

    // Buffers.
    let mut buffers = Vec::new();
    for (i, buffer) in as_array(get(json, "buffers")).iter().enumerate() {
        let byte_length = as_usize(get(buffer, "byteLength"))
            .ok_or_else(|| invalid(format!("buffer {i} has no byteLength")))?;
        let mut data = match as_str(get(buffer, "uri")) {
            Some(uri) => resolve_uri(uri, base_dir, &format!("buffer {i}"))?,
            None => bin_chunk
                .clone()
                .ok_or_else(|| invalid(format!("buffer {i} has no uri and no GLB BIN chunk")))?,
        };
        if data.len() < byte_length {
            return Err(invalid(format!(
                "buffer {i} is {} bytes, declares {byte_length}",
                data.len()
            )));
        }
        data.truncate(byte_length);
        buffers.push(data);
    }
    let doc = Document { json, buffers };

    // Images / textures.
    let mut textures = Vec::new();
    for (i, image_json) in as_array(get(json, "images")).iter().enumerate() {
        let bytes = if let Some(view) = as_usize(get(image_json, "bufferView")) {
            doc.buffer_view_bytes(view)?.to_vec()
        } else if let Some(uri) = as_str(get(image_json, "uri")) {
            resolve_uri(uri, base_dir, &format!("image {i}"))?
        } else {
            return Err(invalid(format!("image {i} has neither bufferView nor uri")));
        };
        let decoded = image::load_from_memory(&bytes).map_err(|e| {
            unsupported(format!(
                "image {i} cannot be decoded (PNG/JPEG supported): {e}"
            ))
        })?;
        let rgba = decoded.to_rgba8();
        let (width, height) = (rgba.width(), rgba.height());
        textures.push(TextureImage {
            width,
            height,
            rgba: rgba.into_raw(),
        });
    }
    // texture index -> image index
    let texture_sources: Vec<Option<usize>> = as_array(get(json, "textures"))
        .iter()
        .map(|t| as_usize(get(t, "source")))
        .collect();

    // Materials.
    let mut materials = Vec::new();
    for (i, material) in as_array(get(json, "materials")).iter().enumerate() {
        let pbr = get(material, "pbrMetallicRoughness");
        let base_color = pbr
            .and_then(|p| f32_array::<4>(get(p, "baseColorFactor")))
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
        let base_color_texture = match pbr.and_then(|p| get(p, "baseColorTexture")) {
            Some(texture) => {
                let tex_index = as_usize(get(texture, "index")).ok_or_else(|| {
                    invalid(format!("material {i} baseColorTexture has no index"))
                })?;
                let image_index = texture_sources
                    .get(tex_index)
                    .copied()
                    .flatten()
                    .ok_or_else(|| {
                        invalid(format!(
                            "material {i} texture {tex_index} has no image source"
                        ))
                    })?;
                Some(image_index)
            }
            None => None,
        };
        // Wave 11: normal/occlusion/emissive/metallic-roughness
        // texture slots are shaded (RM-1258/RM-1259).
        let slot_texture =
            |holder: Option<&Value>, key: &str| -> Result<Option<usize>, CharacterError> {
                match holder.and_then(|h| get(h, key)) {
                    Some(texture) => {
                        let tex_index = as_usize(get(texture, "index"))
                            .ok_or_else(|| invalid(format!("material {i} {key} has no index")))?;
                        let image_index = texture_sources
                            .get(tex_index)
                            .copied()
                            .flatten()
                            .ok_or_else(|| {
                                invalid(format!(
                                    "material {i} texture {tex_index} has no image source"
                                ))
                            })?;
                        Ok(Some(image_index))
                    }
                    None => Ok(None),
                }
            };
        let normal_texture = slot_texture(Some(material), "normalTexture")?;
        let occlusion_texture = slot_texture(Some(material), "occlusionTexture")?;
        let emissive_texture = slot_texture(Some(material), "emissiveTexture")?;
        let metallic_roughness_texture = slot_texture(pbr, "metallicRoughnessTexture")?;
        let extensions = get(material, "extensions");
        let ext = |name: &str| extensions.and_then(|e| get(e, name));
        let alpha_mode = match as_str(get(material, "alphaMode")).unwrap_or("OPAQUE") {
            "OPAQUE" => AlphaMode::Opaque,
            "MASK" => AlphaMode::Mask {
                cutoff: as_f32(get(material, "alphaCutoff")).unwrap_or(0.5),
            },
            "BLEND" => AlphaMode::Blend,
            other => return Err(invalid(format!("material {i} alphaMode '{other}'"))),
        };
        materials.push(Material {
            name: as_str(get(material, "name"))
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("material_{i}")),
            base_color,
            base_color_texture,
            double_sided: get(material, "doubleSided")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            alpha_mode,
            metallic: pbr
                .and_then(|p| as_f32(get(p, "metallicFactor")))
                .unwrap_or(1.0)
                .clamp(0.0, 1.0),
            roughness: pbr
                .and_then(|p| as_f32(get(p, "roughnessFactor")))
                .unwrap_or(1.0)
                .clamp(0.0, 1.0),
            emissive: f32_array::<3>(get(material, "emissiveFactor")).unwrap_or([0.0, 0.0, 0.0]),
            normal_texture,
            occlusion_texture,
            emissive_texture,
            metallic_roughness_texture,
            normal_scale: get(material, "normalTexture")
                .and_then(|t| as_f32(get(t, "scale")))
                .unwrap_or(1.0),
            occlusion_strength: get(material, "occlusionTexture")
                .and_then(|t| as_f32(get(t, "strength")))
                .unwrap_or(1.0),
            clearcoat: ext("KHR_materials_clearcoat")
                .and_then(|e| as_f32(get(e, "clearcoatFactor")))
                .unwrap_or(0.0)
                .clamp(0.0, 1.0),
            clearcoat_roughness: ext("KHR_materials_clearcoat")
                .and_then(|e| as_f32(get(e, "clearcoatRoughnessFactor")))
                .unwrap_or(0.0)
                .clamp(0.0, 1.0),
            sheen: ext("KHR_materials_sheen")
                .and_then(|e| f32_array::<3>(get(e, "sheenColorFactor")))
                .map(|c| c[0].max(c[1]).max(c[2]))
                .unwrap_or(0.0)
                .clamp(0.0, 1.0),
            transmission: ext("KHR_materials_transmission")
                .and_then(|e| as_f32(get(e, "transmissionFactor")))
                .unwrap_or(0.0)
                .clamp(0.0, 1.0),
            ior: ext("KHR_materials_ior")
                .and_then(|e| as_f32(get(e, "ior")))
                .unwrap_or(1.5)
                .clamp(1.0, 2.5),
        });
    }

    // Meshes.
    let mut meshes = Vec::new();
    for (i, mesh) in as_array(get(json, "meshes")).iter().enumerate() {
        let mut primitives = Vec::new();
        for (j, primitive) in as_array(get(mesh, "primitives")).iter().enumerate() {
            let mode = as_usize(get(primitive, "mode")).unwrap_or(4);
            if mode != 4 {
                return Err(unsupported(format!(
                    "mesh {i} primitive {j} mode {mode} (only triangles)"
                )));
            }
            let attributes = get(primitive, "attributes")
                .ok_or_else(|| invalid(format!("mesh {i} primitive {j} has no attributes")))?;
            let position_index = as_usize(get(attributes, "POSITION"))
                .ok_or_else(|| invalid(format!("mesh {i} primitive {j} has no POSITION")))?;
            let positions = doc.accessor_vec3(position_index)?;
            let count = positions.len();
            let indices = match as_usize(get(primitive, "indices")) {
                Some(index) => {
                    let (flat, index_count, components) = doc.accessor_f32(index)?;
                    if components != 1 {
                        return Err(invalid(format!("indices accessor {index} must be SCALAR")));
                    }
                    (0..index_count)
                        .map(|k| flat[k] as u32)
                        .collect::<Vec<u32>>()
                }
                None => (0..count as u32).collect(),
            };
            if indices.len() % 3 != 0 {
                return Err(invalid(format!(
                    "mesh {i} primitive {j} index count {} is not a multiple of 3",
                    indices.len()
                )));
            }
            if indices.iter().any(|&idx| idx as usize >= count) {
                return Err(invalid(format!(
                    "mesh {i} primitive {j} has an index out of range"
                )));
            }
            let normals = match as_usize(get(attributes, "NORMAL")) {
                Some(index) => {
                    let normals = doc.accessor_vec3(index)?;
                    if normals.len() != count {
                        return Err(invalid(format!(
                            "mesh {i} primitive {j} NORMAL count mismatch"
                        )));
                    }
                    normals
                }
                // Fox and friends ship without normals: compute
                // smooth vertex normals from the triangles.
                None => compute_normals(&positions, &indices),
            };
            let uvs = match as_usize(get(attributes, "TEXCOORD_0")) {
                Some(index) => {
                    let uvs = doc.accessor_vec2(index)?;
                    if uvs.len() != count {
                        return Err(invalid(format!(
                            "mesh {i} primitive {j} TEXCOORD_0 count mismatch"
                        )));
                    }
                    Some(uvs)
                }
                None => None,
            };
            let colors = match as_usize(get(attributes, "COLOR_0")) {
                Some(index) => {
                    let colors = doc.accessor_vec4(index)?;
                    if colors.len() != count {
                        return Err(invalid(format!(
                            "mesh {i} primitive {j} COLOR_0 count mismatch"
                        )));
                    }
                    Some(colors)
                }
                None => None,
            };
            let joints = match as_usize(get(attributes, "JOINTS_0")) {
                Some(index) => {
                    let (flat, joint_count, components) = doc.accessor_f32(index)?;
                    if components != 4 || joint_count != count {
                        return Err(invalid(format!(
                            "mesh {i} primitive {j} JOINTS_0 must be VEC4 matching POSITION"
                        )));
                    }
                    Some(
                        (0..count)
                            .map(|k| {
                                [
                                    flat[k * 4] as u16,
                                    flat[k * 4 + 1] as u16,
                                    flat[k * 4 + 2] as u16,
                                    flat[k * 4 + 3] as u16,
                                ]
                            })
                            .collect(),
                    )
                }
                None => None,
            };
            let weights = match as_usize(get(attributes, "WEIGHTS_0")) {
                Some(index) => {
                    let weights = doc.accessor_vec4(index)?;
                    if weights.len() != count {
                        return Err(invalid(format!(
                            "mesh {i} primitive {j} WEIGHTS_0 count mismatch"
                        )));
                    }
                    Some(weights)
                }
                None => None,
            };
            if joints.is_some() != weights.is_some() {
                return Err(invalid(format!(
                    "mesh {i} primitive {j} must have both JOINTS_0 and WEIGHTS_0 or neither"
                )));
            }
            // Morph targets (RM-1237): POSITION/NORMAL deltas.
            // Wave 13: extras.targetNames names them for
            // facial/corrective channels.
            let target_names: Vec<String> = get(mesh, "extras")
                .and_then(|extras| get(extras, "targetNames"))
                .map(|names| {
                    as_array(Some(names))
                        .iter()
                        .map(|n| n.as_str().unwrap_or_default().to_string())
                        .collect()
                })
                .unwrap_or_default();
            let mut morph_targets = Vec::new();
            for (t, target) in as_array(get(primitive, "targets")).iter().enumerate() {
                let position_deltas = match as_usize(get(target, "POSITION")) {
                    Some(index) => {
                        let deltas = doc.accessor_vec3(index)?;
                        if deltas.len() != count {
                            return Err(invalid(format!(
                                "mesh {i} primitive {j} morph target {t} POSITION count mismatch"
                            )));
                        }
                        deltas
                    }
                    None => vec![[0.0; 3]; count],
                };
                let normal_deltas = match as_usize(get(target, "NORMAL")) {
                    Some(index) => {
                        let deltas = doc.accessor_vec3(index)?;
                        if deltas.len() != count {
                            return Err(invalid(format!(
                                "mesh {i} primitive {j} morph target {t} NORMAL count mismatch"
                            )));
                        }
                        deltas
                    }
                    None => vec![[0.0; 3]; count],
                };
                morph_targets.push(crate::MorphTarget {
                    name: target_names.get(t).cloned().unwrap_or_default(),
                    position_deltas,
                    normal_deltas,
                });
            }
            primitives.push(Primitive {
                positions,
                normals,
                uvs,
                colors,
                joints,
                weights,
                indices,
                material: as_usize(get(primitive, "material")),
                morph_targets,
            });
        }
        let mesh_weights: Vec<f32> = as_array(get(mesh, "weights"))
            .iter()
            .filter_map(|w| w.as_f64().map(|v| v as f32))
            .collect();
        if mesh_weights.iter().any(|w| !w.is_finite()) {
            return Err(invalid(format!("mesh {i} morph weights must be finite")));
        }
        meshes.push(Mesh {
            name: as_str(get(mesh, "name"))
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("mesh_{i}")),
            primitives,
            weights: mesh_weights,
        });
    }

    // Nodes.
    let mut nodes = Vec::new();
    for (i, node) in as_array(get(json, "nodes")).iter().enumerate() {
        let rest = if let Some(matrix) = f32_array::<16>(get(node, "matrix")) {
            let (translation, rotation, scale) = Mat4(matrix).decompose();
            Trs {
                translation,
                rotation,
                scale,
            }
        } else {
            Trs {
                translation: f32_array::<3>(get(node, "translation")).unwrap_or([0.0; 3]),
                rotation: f32_array::<4>(get(node, "rotation")).unwrap_or([0.0, 0.0, 0.0, 1.0]),
                scale: f32_array::<3>(get(node, "scale")).unwrap_or([1.0; 3]),
            }
        };
        nodes.push(Node {
            name: as_str(get(node, "name"))
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("node_{i}")),
            children: as_array(get(node, "children"))
                .iter()
                .filter_map(|c| c.as_u64().map(|n| n as usize))
                .collect(),
            rest,
            mesh: as_usize(get(node, "mesh")),
            skin: as_usize(get(node, "skin")),
            morph_weights: {
                let weights: Vec<f32> = as_array(get(node, "weights"))
                    .iter()
                    .filter_map(|w| w.as_f64().map(|v| v as f32))
                    .collect();
                if weights.is_empty() {
                    None
                } else if weights.iter().any(|w| !w.is_finite()) {
                    return Err(invalid(format!("node {i} morph weights must be finite")));
                } else {
                    Some(weights)
                }
            },
        });
    }
    let mut parents: Vec<Option<usize>> = vec![None; nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        for &child in &node.children {
            if child >= nodes.len() {
                return Err(invalid(format!("node {i} child {child} out of range")));
            }
            if parents[child].is_some() {
                return Err(invalid(format!(
                    "node {child} has two parents (glTF hierarchy must be a tree)"
                )));
            }
            parents[child] = Some(i);
        }
    }
    let scene_index = as_usize(get(json, "scene")).unwrap_or(0);
    let roots: Vec<usize> = as_array(get(json, "scenes"))
        .get(scene_index)
        .map(|scene| {
            as_array(get(scene, "nodes"))
                .iter()
                .filter_map(|n| n.as_u64().map(|v| v as usize))
                .collect()
        })
        .filter(|roots: &Vec<usize>| !roots.is_empty())
        .unwrap_or_else(|| {
            parents
                .iter()
                .enumerate()
                .filter(|(_, p)| p.is_none())
                .map(|(i, _)| i)
                .collect()
        });
    for &root in &roots {
        if root >= nodes.len() {
            return Err(invalid(format!("scene root node {root} out of range")));
        }
    }

    // Skins.
    let mut skins = Vec::new();
    for (i, skin) in as_array(get(json, "skins")).iter().enumerate() {
        let joints: Vec<usize> = as_array(get(skin, "joints"))
            .iter()
            .filter_map(|j| j.as_u64().map(|n| n as usize))
            .collect();
        if joints.iter().any(|&j| j >= nodes.len()) {
            return Err(invalid(format!("skin {i} has a joint out of range")));
        }
        let inverse_bind_matrices = match as_usize(get(skin, "inverseBindMatrices")) {
            Some(index) => {
                let (flat, count, components) = doc.accessor_f32(index)?;
                if components != 16 || count != joints.len() {
                    return Err(invalid(format!(
                        "skin {i} inverseBindMatrices must be MAT4 per joint"
                    )));
                }
                (0..count)
                    .map(|k| {
                        let mut m = [0.0f32; 16];
                        m.copy_from_slice(&flat[k * 16..k * 16 + 16]);
                        Mat4(m)
                    })
                    .collect()
            }
            None => vec![Mat4::identity(); joints.len()],
        };
        skins.push(Skin {
            joints,
            inverse_bind_matrices,
            skeleton: as_usize(get(skin, "skeleton")),
        });
    }

    // Animations.
    let mut clips = Vec::new();
    for (i, animation) in as_array(get(json, "animations")).iter().enumerate() {
        let samplers = as_array(get(animation, "samplers"));
        let mut channels = Vec::new();
        let mut duration = 0.0f32;
        for channel in as_array(get(animation, "channels")) {
            let sampler_index = as_usize(get(channel, "sampler"))
                .ok_or_else(|| invalid(format!("animation {i} channel has no sampler")))?;
            let sampler = samplers.get(sampler_index).ok_or_else(|| {
                invalid(format!(
                    "animation {i} sampler {sampler_index} out of range"
                ))
            })?;
            let target = get(channel, "target")
                .ok_or_else(|| invalid(format!("animation {i} channel has no target")))?;
            let node = as_usize(get(target, "node"))
                .ok_or_else(|| invalid(format!("animation {i} channel target has no node")))?;
            if node >= nodes.len() {
                return Err(invalid(format!(
                    "animation {i} channel targets node {node} out of range"
                )));
            }
            let path = match as_str(get(target, "path")) {
                Some("translation") => ChannelPath::Translation,
                Some("rotation") => ChannelPath::Rotation,
                Some("scale") => ChannelPath::Scale,
                Some("weights") => ChannelPath::Weights,
                other => return Err(invalid(format!("animation {i} channel path {other:?}"))),
            };
            let interpolation = match as_str(get(sampler, "interpolation")).unwrap_or("LINEAR") {
                "LINEAR" => Interpolation::Linear,
                "STEP" => Interpolation::Step,
                "CUBICSPLINE" => Interpolation::CubicSpline,
                other => return Err(unsupported(format!("animation interpolation '{other}'"))),
            };
            let input = as_usize(get(sampler, "input"))
                .ok_or_else(|| invalid(format!("animation {i} sampler has no input")))?;
            let (times, time_count, time_components) = doc.accessor_f32(input)?;
            if time_components != 1 || time_count == 0 {
                return Err(invalid(format!(
                    "animation {i} sampler input must be non-empty SCALAR times"
                )));
            }
            if times.windows(2).any(|w| w[1] < w[0]) {
                return Err(invalid(format!(
                    "animation {i} sampler times must be non-decreasing"
                )));
            }
            duration = duration.max(*times.last().unwrap_or(&0.0));
            let output = as_usize(get(sampler, "output"))
                .ok_or_else(|| invalid(format!("animation {i} sampler has no output")))?;
            if path == ChannelPath::Weights {
                // Wave 18: animated morph weights. Output is
                // SCALAR, stride = morph target count of the
                // target node's mesh.
                let (flat, count, components) = doc.accessor_f32(output)?;
                if components != 1 {
                    return Err(invalid(format!(
                        "animation {i} weights output must be SCALAR"
                    )));
                }
                let keys = time_count
                    * match interpolation {
                        Interpolation::CubicSpline => 3,
                        _ => 1,
                    };
                if keys == 0 || count % keys != 0 {
                    return Err(invalid(format!(
                        "animation {i} weights output {count} not divisible by {keys} keys"
                    )));
                }
                let stride = count / keys;
                if flat.iter().any(|w| !w.is_finite()) {
                    return Err(invalid(format!(
                        "animation {i} morph weights must be finite"
                    )));
                }
                channels.push(Channel {
                    node,
                    path,
                    interpolation,
                    times,
                    values: Vec::new(),
                    weights: flat,
                    weight_stride: stride,
                });
                continue;
            }
            let values = doc.accessor_vec4(output)?;
            let expected = time_count
                * match interpolation {
                    Interpolation::CubicSpline => 3,
                    _ => 1,
                };
            if values.len() != expected {
                return Err(invalid(format!(
                    "animation {i} sampler output has {} values, expected {expected}",
                    values.len()
                )));
            }
            channels.push(Channel {
                node,
                path,
                interpolation,
                times,
                values,
                weights: Vec::new(),
                weight_stride: 0,
            });
        }
        clips.push(Clip {
            name: as_str(get(animation, "name"))
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("clip_{i}")),
            duration,
            channels,
        });
    }

    Ok(Model {
        nodes,
        roots,
        parents,
        meshes,
        materials,
        textures,
        skins,
        clips,
    })
}

/// Smooth vertex normals from triangles (for assets without NORMAL).
fn compute_normals(positions: &[[f32; 3]], indices: &[u32]) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0f32; 3]; positions.len()];
    for triangle in indices.chunks_exact(3) {
        let (a, b, c) = (
            positions[triangle[0] as usize],
            positions[triangle[1] as usize],
            positions[triangle[2] as usize],
        );
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let face = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        for &index in triangle {
            let n = &mut normals[index as usize];
            n[0] += face[0];
            n[1] += face[1];
            n[2] += face[2];
        }
    }
    normals.iter().map(|n| normalize3(*n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip_values() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("AAEC").unwrap(), vec![0, 1, 2]);
        assert!(decode_base64("!!!").is_err());
    }

    #[test]
    fn compute_normals_for_flat_triangle() {
        let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
        let normals = compute_normals(&positions, &[0, 1, 2]);
        for normal in normals {
            assert_eq!(normal, [0.0, 1.0, 0.0]);
        }
    }
}
