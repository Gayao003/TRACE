use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    auth, bank_pickups, dashboard, dsr_reports, master_lovs, restored_master_lovs, settled_bank_pickups,
    shift_collections, shift_deposits, social_auth, users, vds_entries,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.post("/register", auth::register);
        route.post("/forgot-password", auth::send_reset_link);
        route.get("/reset-password/{token}", auth::show_reset_password);
        route.post("/reset-password", auth::reset_password);
        route.get("/auth/google/redirect", social_auth::redirect);
        route.get("/api/auth/callback/google", social_auth::callback);
    });

    route.middleware(Authenticate).group(|route| {
        route.redirect("/", "/dashboard");
        route.get("/dashboard", dashboard::show);
        route.post("/logout", auth::logout);

        resource!(shift_deposits::{index, store, update, destroy});
        resource!(shift_collections::{index, store, update, destroy});
        resource!(bank_pickups::{index, store, update, destroy});
        route.post("/bank-pickups/settle-due", settled_bank_pickups::store);

        route.get("/vds-registry", vds_entries::index);
        route.post("/vds-registry", vds_entries::store);
        route.put("/vds-registry/{vds_entry}", vds_entries::update);
        route.patch("/vds-registry/{vds_entry}", vds_entries::update);
        route.delete("/vds-registry/{vds_entry}", vds_entries::destroy);

        route.get("/dsr-fuel-sales", dsr_reports::index);
        route.post("/dsr-fuel-sales", dsr_reports::store);
        route.put("/dsr-fuel-sales/{dsr_report}", dsr_reports::update);
        route.patch("/dsr-fuel-sales/{dsr_report}", dsr_reports::update);
        route.delete("/dsr-fuel-sales/{dsr_report}", dsr_reports::destroy);

        route.get("/master-data", master_lovs::index);
        route.put("/master-data", master_lovs::update);
        route.post("/master-data/restore", restored_master_lovs::store);

        resource!(users::{index, store, update, destroy});
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
