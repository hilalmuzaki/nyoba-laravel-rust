use laravel::model::{Faker, IntoCreate, create, factory, model};

#[model]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub description: String,
}