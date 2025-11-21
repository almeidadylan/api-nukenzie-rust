use crate::service::users::list_all_users_service::list_all_users_service;

pub fn list_all_users_controller() {
    // Chama o serviço para listar todos os usuários
    match list_all_users_service() {
        Ok(users) => println!("{:?}", users),
        Err(_) => println!("Erro ao listar usuários")
    }
}