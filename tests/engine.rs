#![allow(unused)]
use std::marker::PhantomData;

use axum::extract::FromRef;
use axum::extract::FromRequest;
use axum::extract::FromRequestParts;
use axum_template::engine::Engine;
use axum_template::TemplateEngine;
use rstest::*;

struct AssertImpl<E, S>(pub E, PhantomData<S>)
where
    E: Send + Sync + TemplateEngine + FromRef<S>;

#[derive(serde::Serialize)]
struct Person {
    name: &'static str,
}

#[cfg(feature = "tera")]
#[rstest]
fn engine_teras_assert_impl() {
    AssertImpl(Engine::new(tera::Tera::default()), Default::default());
}

#[cfg(feature = "tera")]
#[rstest]
fn engine_tera_renders_serializable_data() -> anyhow::Result<()> {
    let mut engine = tera::Tera::default();
    engine.add_raw_template("hello", "Hello {{ name }}!")?;
    let rendered = Engine::new(engine).render("hello", Person { name: "Ferris" })?;

    assert_eq!(rendered, "Hello Ferris!");
    Ok(())
}

#[cfg(feature = "handlebars")]
#[rstest]
fn engine_handlebars_assert_impl() {
    let phantom: PhantomData<()> = Default::default();
    AssertImpl(
        Engine::new(handlebars::Handlebars::new()),
        Default::default(),
    );
}

#[cfg(feature = "minijinja")]
#[rstest]
fn engine_minijinja_assert_impl() {
    let phantom: PhantomData<()> = Default::default();
    AssertImpl(
        Engine::new(minijinja::Environment::new()),
        Default::default(),
    );
}

#[cfg(feature = "minijinja")]
#[rstest]
fn engine_minijinja_renders_serializable_data() -> anyhow::Result<()> {
    let mut engine = minijinja::Environment::new();
    engine.add_template("hello", "Hello {{ name }}!")?;
    let rendered = Engine::new(engine).render("hello", Person { name: "Ferris" })?;

    assert_eq!(rendered, "Hello Ferris!");
    Ok(())
}
