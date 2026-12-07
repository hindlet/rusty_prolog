use std::collections::HashMap;




#[derive(Default)]
pub struct SymbolTable {
    map: HashMap<String, usize>,
    entries: Vec<SymbolTableEntry>
}

impl SymbolTable {
    fn get_id(&mut self, symbol: &str) -> usize {
        match self.map.get(symbol) {
            Some(id) => *id,
            None => {
                let id = self.entries.len();
                self.entries.push(SymbolTableEntry::new(symbol.to_string()));
                self.map.insert(symbol.to_string(), id);
                return id
            }
        }
    }
}

pub struct SymbolTableEntry {
    name: String,
    // entry_type: String, // TODO: Actual Struct
}

impl SymbolTableEntry {
    fn new(name: String) -> Self {
        SymbolTableEntry{
            name
        }
    }
}