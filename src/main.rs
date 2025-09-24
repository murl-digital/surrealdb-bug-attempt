use std::time::Duration;

use rand::random;
use serde::{Deserialize, Serialize};
use surrealdb::{
    Surreal,
    engine::local::{Db, RocksDb},
};

#[derive(Serialize, Deserialize)]
struct TestData {
    string: String,
    int: i32,
}

#[tokio::main]
async fn main() {
    let connection: Surreal<Db> = Surreal::new::<RocksDb>("local.db").await.unwrap();
    connection.use_ns("test").use_db("test").await.unwrap();

    for _ in 0..1000 {
        let connection = connection.clone();
        tokio::spawn(async move {
            //tokio::time::sleep(Duration::from_millis(rand::random_range(10..=2000))).await;
            let result: Option<TestData> = connection
                .create("test")
                .content(TestData {
                    string: "hi!".into(),
                    int: random(),
                })
                .await
                .unwrap();
        });
    }
}
