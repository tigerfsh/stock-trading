use app::models::{Portfolio, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Alice"),
            ("email", "alice@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.name", "Alice");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    let logout = app.post("/logout").with_cookies_from(&response).await;
    logout.assert_redirect_to("/").assert_guest();

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_only_see_their_own_portfolios(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;

    create!(Portfolio {
        user_id: alice.id,
        name: "Alice 组合",
        description: Some("只属于 Alice".to_string()),
    })
    .await?;

    create!(Portfolio {
        user_id: bob.id,
        name: "Bob 组合",
        description: Some("只属于 Bob".to_string()),
    })
    .await?;

    app.get("/portfolios")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_see("Alice 组合")
        .assert_dont_see("Bob 组合");

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_portfolio(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/portfolios")
        .acting_as(&user)
        .form([("name", "趋势观察"), ("description", "用于观察上升通道标的")])
        .await
        .assert_redirect_to("/portfolios");

    let portfolio = Portfolio::query()
        .filter(Portfolio::user_id.eq(user.id))
        .first()
        .await?
        .expect("portfolio should have been created");

    assert_eq!(portfolio.name, "趋势观察");

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_rate_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_status(429);

    Ok(())
}

#[laravel::test]
async fn successful_login_resets_failed_attempt_counter(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..4 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}
