use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    ai, auth, backtests, dashboard, instruments, market, portfolios, screener, strategies, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);

        route.get("/screener", screener::index);
        route.post("/screener/run", screener::run);
        route.post("/market/sync", market::sync);
        route.post("/strategies/{version_id}/publish", strategies::publish);
        route.get("/screener/runs/{id}", screener::show);
        route.get("/instruments/{id}", instruments::show);

        route.get("/backtests", backtests::index);
        route.post("/backtests", backtests::store);
        route.get("/backtests/{id}", backtests::show);

        route.get("/portfolios", portfolios::index);
        route.post("/portfolios", portfolios::store);
        route.get("/portfolios/{id}", portfolios::show);
        route.post("/portfolios/{id}/holdings", portfolios::store_holding);

        route.get("/ai-assistant", ai::index);
        route.post("/ai-assistant", ai::ask);

        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
