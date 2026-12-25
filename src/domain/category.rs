use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CategoryId(pub Uuid);

impl CategoryId {
    fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

#[derive(Debug, Clone)]
pub struct CategoryName(pub String);

impl CategoryName {
    pub fn new(name: &str) -> Self {
        Self(name.into())
    }
}

#[derive(Debug, Clone)]
pub struct Category {
    pub id: CategoryId,
    pub name: CategoryName,
}

impl Category {
    pub fn new(name: CategoryName) -> Self {
        Self {
            id: CategoryId::new(),
            name,
        }
    }

    pub fn from_parts(id: CategoryId, name: CategoryName) -> Self {
        Self { id, name }
    }
}
