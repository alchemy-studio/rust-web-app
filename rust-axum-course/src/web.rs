pub mod mw_auth;
pub mod routes_login;
pub mod routes_tickets;
use tower_cookies::{Cookies, Cookie};
use crate::crypt::token::generate_web_token;
use crate::error::Result;

pub const AUTH_TOKEN: &str = "auth-token";

fn set_token_cookie(cookies: &Cookies, user: &str, salt: &str) -> Result<()> {
    let token = generate_web_token(user, salt)?;

    let mut cookie = Cookie::new(AUTH_TOKEN, token.to_string());
    cookie.set_http_only(true);
    cookie.set_path("/");

    cookies.add(cookie);

    Ok(())
}
