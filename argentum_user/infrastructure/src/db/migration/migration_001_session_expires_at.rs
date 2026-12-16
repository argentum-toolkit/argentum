//table_name_prefix = "ag_user_"
pub fn up(table_name_prefix: &str) -> Vec<String> {
    let mut queries = vec![];
    // language=SQL

    // SESSION EXPIRATION
    queries.push(format!(
        "ALTER TABLE {prefix}session ADD COLUMN expires_at timestamptz;",
        prefix = table_name_prefix
    ));

    queries.push(format!(
        "UPDATE {prefix}session SET expires_at = created_at + interval '90 days';",
        prefix = table_name_prefix
    ));

    queries.push(format!(
        "ALTER TABLE {prefix}session ALTER COLUMN expires_at SET NOT NULL;",
        prefix = table_name_prefix
    ));

    queries
}
