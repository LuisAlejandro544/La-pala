//! Parser sencillo de archivos `.txt` clave=valor para textos editables desde el teléfono.

use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct TextTable {
    entries: HashMap<String, String>,
}

impl TextTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn parse_and_merge(&mut self, content: &str) {
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                self.entries.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }

    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.entries.get(key).map(|s| s.as_str()).unwrap_or(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_claves_ignora_comentarios_y_devuelve_texto() {
        let mut t = TextTable::new();
        t.parse_and_merge("# Comentario\n\ndlg_its_a_shovel=¡¡NO!! ¡ES UNA PALA!\nbtn_play=JUGAR\n");
        assert_eq!(t.get("dlg_its_a_shovel"), "¡¡NO!! ¡ES UNA PALA!");
        assert_eq!(t.get("btn_play"), "JUGAR");
        assert_eq!(t.len(), 2);
    }
}
