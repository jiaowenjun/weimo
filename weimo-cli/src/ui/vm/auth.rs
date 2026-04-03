use crate::app::AppState;
use crate::application::StatusMessage;

pub(crate) struct LoginVm<'a> {
    pub username: &'a str,
    pub password_len: usize,
    pub focus: usize,
    pub status: &'a StatusMessage,
}

impl<'a> LoginVm<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self {
            username: &state.login.username,
            password_len: state.login.password.chars().count(),
            focus: state.login.focus,
            status: &state.global.status,
        }
    }
}

pub(crate) struct RegisterVm<'a> {
    pub username: &'a str,
    pub password_len: usize,
    pub nickname: &'a str,
    pub focus: usize,
    pub status: &'a StatusMessage,
}

impl<'a> RegisterVm<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self {
            username: &state.register.username,
            password_len: state.register.password.chars().count(),
            nickname: &state.register.nickname,
            focus: state.register.focus,
            status: &state.global.status,
        }
    }
}
