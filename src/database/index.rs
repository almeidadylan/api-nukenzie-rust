use std::sync::Arc;
use tokio::sync::RwLock;

// Nosso “banco de dados” em memória
pub type Database = Arc<RwLock<Vec<String>>>;

// Função que cria o database
pub fn init_db() -> Database {
    Arc::new(RwLock::new(Vec::new()))
}