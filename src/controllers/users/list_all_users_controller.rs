use crate::services::users::list_all_users_service::list_all_users_service;

pub fn list_all_users_controller() {
    // Chama o serviço para listar todos os usuários
    try {
        let users = list_all_users_service();

        // Retorna a lista de usuários (aqui apenas imprimimos para simplificação)
        println!("{:?}", users)

    } catch {
        println!("Erro ao listar usuários")
    }
    
}