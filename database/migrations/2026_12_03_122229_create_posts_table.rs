use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title").max_length(255);
            table.string("slug").max_length(255).unique();
            table.long_text("description");
            table.timestamps();
        })
        .await
}
