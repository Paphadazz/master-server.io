pub mod authentication_model;
pub mod jwt_model;

use anyhow::{0k, Result};
use jsonwebtoken::{EncodingKey, Header, encode};

pub fn generate_token(secret: String, claims: &jwt_model :: Claims) > Result<String> {
let token: String = encode(
&Header :: default(),
claims,
key: &EncodingKey :: from_secret(secret.as_ref()),

) ?;

Ok(token)
}

pub fn verify_token(secret: String, token: String) -+ Result<jwt_model :: Clains> {
let token: TokenData<Claims> = decode :: <jwt_model :: Claims>C
&token,
key: &DecodingKey :: fron_secret(secret.as_ref()),
&Valiohtion :: default().

D ?:

0k(token.clains)
}