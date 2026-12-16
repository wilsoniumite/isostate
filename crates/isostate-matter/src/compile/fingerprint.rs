//! Shared by the opening-sales probe and the Matter compile. This is a freshness check
//! for their TOML inputs. Changes to the core's rules still call for a new measurement.

/// Ignore comments, whitespace, the location of the compiled world and the stock
/// being measured. The order of arrays (including the order of goods) matters.
pub fn fingerprint(base: &str, base_tasks: &str, overlay: &str, tasks: &str, params: &str) -> Result<String, String> {
    let mut hash = 0xcbf29ce484222325_u64;
    for (name, text) in [("base", base), ("base tasks", base_tasks), ("world", overlay), ("tasks", tasks), ("params", params)] {
        let mut table = toml::from_str::<toml::Table>(text).map_err(|e| format!("{name}: {e}"))?;
        if matches!(name, "base" | "world") {
            let goods = table.get_mut("meta").and_then(|m| m.get_mut("goods")).and_then(|v| v.as_array_mut())
                .ok_or_else(|| format!("{name}: missing meta.goods"))?;
            for g in goods {
                g.as_table_mut().ok_or_else(|| format!("{name}: expected a good"))?.remove("stock0");
            }
        } else if name == "params" {
            for (section, path) in [("tree", "world"), ("tasks", "file")] {
                if let Some(t) = table.get_mut(section).and_then(|v| v.as_table_mut()) {
                    t.remove(path);
                }
            }
        }
        let canonical = toml::to_string(&table).map_err(|e| format!("{name}: {e}"))?;
        // FNV-1a, with a boundary between documents.
        for b in canonical.bytes().chain([0]) {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    Ok(format!("{hash:016x}"))
}
