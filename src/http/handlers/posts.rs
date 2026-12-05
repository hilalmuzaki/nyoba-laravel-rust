use laravel::inertia::{self, Page, props};

pub async fn index() -> Page {
    inertia::render("Index", props! { laravelVersion => laravel::VERSION })
}

pub async fn create() -> Page {
    inertia::render("Create", props! { laravelVersion => laravel::VERSION })
}

pub async fn show() -> Page {
    inertia::render("Show", props! { laravelVersion => laravel::VERSION })
}