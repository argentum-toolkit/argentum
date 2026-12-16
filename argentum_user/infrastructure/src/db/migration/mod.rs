mod migration_000_init;
mod migration_001_session_expires_at;

use argentum_db_infrastructure::slqx_postgres::migration::MigrationCollection;

pub fn up(table_name_prefix: &str) -> MigrationCollection {
    MigrationCollection::from([
        ("000_init".into(), migration_000_init::up(table_name_prefix)),
        (
            "001_session_expires_at".into(),
            migration_001_session_expires_at::up(table_name_prefix),
        ),
    ])
}
