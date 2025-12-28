use architecture::repositories::{create, read_one, read_to_json};
use architecture::{
    chapter1,
    entities::{allocations::Allocation, batches::Batch, order_lines::OrderLine},
};
use chrono::Local;
use serde_json::json;
use sqlx::Executor;
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

async fn in_memory_db() -> SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap()
}

async fn start_mappers(db: &SqlitePool) {
    db.execute(
        "CREATE TABLE test_table (
                id INTEGER PRIMARY KEY,
                name TEXT,
                age INTEGER,
                active INTEGER
            )",
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn test_query_to_json_try_decode() {
    let db = in_memory_db().await;
    start_mappers(&db).await;
    db.execute(
        "INSERT INTO test_table (name, age, active) VALUES
            ('Alice', 30, 1),
            ('Bob', NULL, 0)",
    )
    .await
    .unwrap();
    let results = read_to_json(&db, "SELECT * FROM test_table").await.unwrap();
    let expected = vec![
        json!({
            "id": 1,
            "name": "Alice",
            "age": 30,
            "active": 1,
        }),
        json!({
            "id": 2,
            "name": "Bob",
            "age": null,
            "active": 0,
        }),
    ];
    assert_eq!(results, expected);
}
