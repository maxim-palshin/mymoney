use uuid::Uuid;

pub struct Account{
    pub id:Uuid,
    pub name: String,
}

impl Account {
    pub fn new(name:&String)->Self{
        Self { id: Uuid::now_v7(), name: name.clone() }
    }
}
