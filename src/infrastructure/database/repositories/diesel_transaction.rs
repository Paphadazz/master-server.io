use std:: sync:: Arc;

use crate :: infrastructure :: database :: postgresql_connection :: PgPoolSquad;

// 1 implementation
pub struct DieselTransaction {
db_pool: Arc<PgPoolSquad>,
}

impl DieselTransaction {
        pub fn new(db_pool: Arc<PgPoolSquad>) > Self {
        Self { db_pool }
    }
}

 