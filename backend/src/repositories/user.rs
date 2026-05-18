use diesel::prelude::*;
use diesel::result::Error as DieselError;

use crate::models::user::{NewUser, User};
use crate::schema::users;

pub struct UserRepository;

impl UserRepository {
    pub fn create(conn: &mut PgConnection, new_user: NewUser) -> Result<User, DieselError> {
        diesel::insert_into(users::table)
            .values(&new_user)
            .get_result(conn)
    }

    pub fn find_by_email(conn: &mut PgConnection, email: &str) -> Result<Option<User>, DieselError> {
        users::table
            .filter(users::email.eq(email))
            .first(conn)
            .optional()
    }
}
