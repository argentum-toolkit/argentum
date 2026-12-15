pub type UserId = uuid::Uuid;

#[derive(Clone)]
pub enum Security {
    Guest,
    Member(UserId),
}
