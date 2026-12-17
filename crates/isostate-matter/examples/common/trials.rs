//! Each comparison starts from the same compiled prices, opening stocks
//! and tasks. Append only the changed lines to a copy of the world.

use std::{fs, path::Path};

pub struct Frozen {
    params: toml::Table,
    content: String,
    pub world: toml::Table,
}

impl Frozen {
    pub fn read(file: &Path) -> Result<Self, String> {
        let read = |p: &Path| fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
        let table = |s: &str| toml::from_str::<toml::Table>(s).map_err(|e| e.to_string());
        let mut params = table(&read(file)?)?;
        let path = params.get("tree").and_then(|v| v.get("world")).and_then(|v| v.as_str())
            .ok_or("no tree.world in the compiled world")?;
        let content = read(Path::new(path))?;
        let world = table(&content)?;
        params.insert("end_year".into(), 1900.into());
        Ok(Self { params, content, world })
    }

    pub fn write(&self, dir: &Path, name: &str, change: &str) -> Result<(), String> {
        let root = dir.join(name);
        let path = root.join("content.toml");
        let text = path.to_str().ok_or("the trial needs a path that TOML can write")?.replace('\\', "/");
        let mut params = self.params.clone();
        let tree = params.get_mut("tree").and_then(|v| v.as_table_mut()).ok_or("no tree in the compiled world")?;
        tree.insert("world".into(), text.into());
        let settings = toml::to_string(&params).map_err(|e| e.to_string())?;
        let body = self.content.clone() + change;
        fs::create_dir_all(&root).map_err(|e| format!("{}: {e}", root.display()))?;
        fs::write(&path, body).map_err(|e| format!("{}: {e}", path.display()))?;
        fs::write(root.join("params.toml"), settings).map_err(|e| format!("{}: {e}", root.display()))?;
        println!("{name}: {}", root.display());
        Ok(())
    }
}
