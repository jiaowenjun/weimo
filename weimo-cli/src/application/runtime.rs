use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::application::command::{
    LoadMemoListData, LoadNextPageData, MemoListFilter, RefreshAllData,
};
use crate::application::{ApiPort, Command, CommandResult, Session, SessionStore};
use crate::model::{MemoId, MemoSearchQuery, MemoTextFilter};

pub struct AppServices {
    pub api: Box<dyn ApiPort + Send>,
    pub session_store: Box<dyn SessionStore + Send + Sync>,
}

pub fn spawn_command_worker(
    services: AppServices,
    event_tx: mpsc::UnboundedSender<crate::application::AppEvent>,
) -> (mpsc::UnboundedSender<Command>, JoinHandle<()>) {
    let (command_tx, mut command_rx) = mpsc::unbounded_channel::<Command>();
    let mut worker = CommandWorker { services };
    let handle = tokio::spawn(async move {
        while let Some(command) = command_rx.recv().await {
            let result = worker.run(command).await;
            if event_tx
                .send(crate::application::AppEvent::CommandFinished(Box::new(
                    result,
                )))
                .is_err()
            {
                break;
            }
        }
    });
    (command_tx, handle)
}

struct CommandWorker {
    services: AppServices,
}

impl CommandWorker {
    async fn run(&mut self, command: Command) -> CommandResult {
        match command {
            Command::AutoLogin { token } => CommandResult::AutoLogin {
                token,
                result: self
                    .services
                    .api
                    .refresh()
                    .await
                    .map(|_| ())
                    .map_err(stringify),
            },
            Command::Login {
                token,
                username,
                info,
            } => {
                let result = match self.services.api.login(info).await {
                    Ok(_) => {
                        let base_url = self.services.api.base_url_string();
                        if !base_url.is_empty()
                            && let Some(refresh_token) = self.services.api.refresh_token()
                        {
                            match self
                                .services
                                .session_store
                                .save(&Session {
                                    version: 1,
                                    base_url,
                                    username: username.clone(),
                                    refresh_token: refresh_token.to_string(),
                                })
                                .await
                            {
                                Ok(()) => {}
                                Err(err) => {
                                    return CommandResult::Login {
                                        token,
                                        result: Err(stringify(err)),
                                    };
                                }
                            }
                        }
                        Ok(())
                    }
                    Err(err) => Err(stringify(err)),
                };
                CommandResult::Login { token, result }
            }
            Command::Register { token, info } => CommandResult::Register {
                token,
                result: self
                    .services
                    .api
                    .register(info)
                    .await
                    .map(|_| ())
                    .map_err(stringify),
            },
            Command::RefreshAll {
                token,
                keep_selected,
                filter,
                page_size,
            } => CommandResult::RefreshAll {
                token,
                keep_selected,
                result: self
                    .load_main_data(&filter, page_size)
                    .await
                    .map_err(stringify),
            },
            Command::LoadMemoList {
                token,
                filter,
                reason,
                page_size,
            } => CommandResult::LoadMemoList {
                token,
                reason,
                result: self
                    .load_memo_list(&filter, page_size)
                    .await
                    .map_err(stringify),
            },
            Command::LoadNextPage {
                token,
                ids,
                desired_select,
            } => CommandResult::LoadNextPage {
                token,
                result: self
                    .load_next_page(ids, desired_select)
                    .await
                    .map_err(stringify),
            },
            Command::LoadMemo { token, id } => CommandResult::LoadMemo {
                token,
                id,
                result: self
                    .services
                    .api
                    .get_memo(id)
                    .await
                    .map(Into::into)
                    .map_err(stringify),
            },
            Command::CreateMemo { token, info } => CommandResult::CreateMemo {
                token,
                result: self.services.api.create_memo(info).await.map_err(stringify),
            },
            Command::UpdateMemo { token, id, info } => CommandResult::UpdateMemo {
                token,
                id,
                info: info.clone(),
                result: self
                    .services
                    .api
                    .update_memo(id, info)
                    .await
                    .map_err(stringify),
            },
            Command::DeleteMemo { token, id } => CommandResult::DeleteMemo {
                token,
                id,
                result: self.services.api.delete_memo(id).await.map_err(stringify),
            },
            Command::ClearSession { token } => {
                self.services.api.set_access_token(None);
                self.services.api.set_refresh_token(None);
                let _ = self.services.session_store.clear().await.map_err(stringify);
                CommandResult::ClearSession { token }
            }
        }
    }

    async fn load_main_data(
        &mut self,
        filter: &MemoListFilter,
        page_size: usize,
    ) -> anyhow::Result<RefreshAllData> {
        let me = self.services.api.get_me().await.ok();
        let stats = self.services.api.get_stats().await.ok();
        let tag_meta = self.services.api.get_tag_meta().await.ok();
        let memo_ids = self.load_memo_ids_for_filter(filter).await?;
        let first_page_ids = memo_ids.iter().take(page_size).copied().collect::<Vec<_>>();
        let first_page_memos = self
            .services
            .api
            .get_memos_batch(&first_page_ids)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        Ok(RefreshAllData {
            me,
            stats,
            tag_meta,
            memo_ids,
            first_page_ids,
            first_page_memos,
        })
    }

    async fn load_memo_list(
        &mut self,
        filter: &MemoListFilter,
        page_size: usize,
    ) -> anyhow::Result<LoadMemoListData> {
        let memo_ids = self.load_memo_ids_for_filter(filter).await?;
        let first_page_ids = memo_ids.iter().take(page_size).copied().collect::<Vec<_>>();
        let first_page_memos = self
            .services
            .api
            .get_memos_batch(&first_page_ids)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        Ok(LoadMemoListData {
            memo_ids,
            first_page_ids,
            first_page_memos,
        })
    }

    async fn load_memo_ids_for_filter(
        &mut self,
        filter: &MemoListFilter,
    ) -> anyhow::Result<Vec<MemoId>> {
        let query = MemoSearchQuery {
            tag: filter.tag.clone(),
            text: filter.text.as_ref().map(|text| MemoTextFilter {
                contains: text.clone(),
            }),
        };
        self.services.api.search_memo_ids(&query).await
    }

    async fn load_next_page(
        &mut self,
        ids: Vec<MemoId>,
        desired_select: usize,
    ) -> anyhow::Result<LoadNextPageData> {
        let loaded_until = ids.len();
        let memos = self
            .services
            .api
            .get_memos_batch(&ids)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        Ok(LoadNextPageData {
            ids,
            memos,
            loaded_until,
            desired_select,
        })
    }
}

fn stringify(err: impl std::fmt::Display) -> String {
    err.to_string()
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use anyhow::bail;
    use async_trait::async_trait;
    use tokio::sync::mpsc;

    use crate::application::ports::InMemorySessionStore;
    use crate::application::{AppEvent, Command, CommandToken};
    use crate::model::{
        Memo, MemoCreate, MemoId, MemoSearchQuery, Stats, Token, TreeMeta, User, UserCreate,
        UserLogin,
    };

    use super::*;

    struct SlowMemoApi {
        calls: Arc<Mutex<Vec<MemoId>>>,
    }

    #[async_trait]
    impl ApiPort for SlowMemoApi {
        fn base_url_string(&self) -> String {
            String::new()
        }

        fn set_access_token(&mut self, _token: Option<String>) {}

        fn set_refresh_token(&mut self, _token: Option<String>) {}

        fn refresh_token(&self) -> Option<&str> {
            None
        }

        async fn login(&mut self, _info: UserLogin) -> anyhow::Result<Token> {
            bail!("unused")
        }

        async fn register(&mut self, _info: UserCreate) -> anyhow::Result<User> {
            bail!("unused")
        }

        async fn refresh(&mut self) -> anyhow::Result<Token> {
            bail!("unused")
        }

        async fn get_me(&mut self) -> anyhow::Result<User> {
            bail!("unused")
        }

        async fn get_stats(&mut self) -> anyhow::Result<Stats> {
            bail!("unused")
        }

        async fn get_tag_meta(&mut self) -> anyhow::Result<TreeMeta> {
            bail!("unused")
        }

        async fn search_memo_ids(
            &mut self,
            _query: &MemoSearchQuery,
        ) -> anyhow::Result<Vec<MemoId>> {
            bail!("unused")
        }

        async fn get_memo(&mut self, id: MemoId) -> anyhow::Result<Memo> {
            self.calls.lock().expect("calls mutex poisoned").push(id);
            if id == 1 {
                tokio::time::sleep(Duration::from_millis(40)).await;
            }
            Ok(Memo {
                id,
                ct: format!("ct-{id}"),
                mt: format!("mt-{id}"),
                tags: vec![],
                content: format!("memo-{id}"),
            })
        }

        async fn get_memos_batch(&mut self, _ids: &[MemoId]) -> anyhow::Result<Vec<Memo>> {
            bail!("unused")
        }

        async fn create_memo(&mut self, _info: MemoCreate) -> anyhow::Result<MemoId> {
            bail!("unused")
        }

        async fn update_memo(&mut self, _id: MemoId, _info: MemoCreate) -> anyhow::Result<MemoId> {
            bail!("unused")
        }

        async fn delete_memo(&mut self, _id: MemoId) -> anyhow::Result<MemoId> {
            bail!("unused")
        }
    }

    #[tokio::test]
    async fn worker_processes_commands_in_fifo_order_even_when_first_is_slow() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let services = AppServices {
            api: Box::new(SlowMemoApi {
                calls: Arc::clone(&calls),
            }),
            session_store: Box::new(InMemorySessionStore::default()),
        };
        let (event_tx, mut event_rx) = mpsc::unbounded_channel();
        let (command_tx, _handle) = spawn_command_worker(services, event_tx);

        command_tx
            .send(Command::LoadMemo {
                token: CommandToken {
                    epoch: 1,
                    request_id: 1,
                },
                id: 1,
            })
            .unwrap();
        command_tx
            .send(Command::LoadMemo {
                token: CommandToken {
                    epoch: 1,
                    request_id: 2,
                },
                id: 2,
            })
            .unwrap();

        let first = event_rx.recv().await.expect("first result");
        let second = event_rx.recv().await.expect("second result");

        match first {
            AppEvent::CommandFinished(result) => match *result {
                CommandResult::LoadMemo { id, .. } => assert_eq!(id, 1),
                other => panic!("unexpected first command result: {other:?}"),
            },
            other => panic!("unexpected first event: {other:?}"),
        }
        match second {
            AppEvent::CommandFinished(result) => match *result {
                CommandResult::LoadMemo { id, .. } => assert_eq!(id, 2),
                other => panic!("unexpected second command result: {other:?}"),
            },
            other => panic!("unexpected second event: {other:?}"),
        }
        assert_eq!(*calls.lock().expect("calls mutex poisoned"), vec![1, 2]);
    }

    struct FilterAwareApi {
        calls: Arc<Mutex<Vec<String>>>,
    }

    #[async_trait]
    impl ApiPort for FilterAwareApi {
        fn base_url_string(&self) -> String {
            String::new()
        }

        fn set_access_token(&mut self, _token: Option<String>) {}

        fn set_refresh_token(&mut self, _token: Option<String>) {}

        fn refresh_token(&self) -> Option<&str> {
            None
        }

        async fn login(&mut self, _info: UserLogin) -> anyhow::Result<Token> {
            bail!("unused")
        }

        async fn register(&mut self, _info: UserCreate) -> anyhow::Result<User> {
            bail!("unused")
        }

        async fn refresh(&mut self) -> anyhow::Result<Token> {
            bail!("unused")
        }

        async fn get_me(&mut self) -> anyhow::Result<User> {
            bail!("unused")
        }

        async fn get_stats(&mut self) -> anyhow::Result<Stats> {
            bail!("unused")
        }

        async fn get_tag_meta(&mut self) -> anyhow::Result<TreeMeta> {
            bail!("unused")
        }

        async fn search_memo_ids(
            &mut self,
            query: &MemoSearchQuery,
        ) -> anyhow::Result<Vec<MemoId>> {
            let tag = query.tag.as_deref().unwrap_or("");
            let text = query
                .text
                .as_ref()
                .map(|value| value.contains.as_str())
                .unwrap_or("");
            self.calls
                .lock()
                .expect("calls mutex poisoned")
                .push(format!("search:{tag}:{text}"));
            Ok(vec![9, 8])
        }

        async fn get_memo(&mut self, _id: MemoId) -> anyhow::Result<Memo> {
            bail!("unused")
        }

        async fn get_memos_batch(&mut self, _ids: &[MemoId]) -> anyhow::Result<Vec<Memo>> {
            Ok(Vec::new())
        }

        async fn create_memo(&mut self, _info: MemoCreate) -> anyhow::Result<MemoId> {
            bail!("unused")
        }

        async fn update_memo(&mut self, _id: MemoId, _info: MemoCreate) -> anyhow::Result<MemoId> {
            bail!("unused")
        }

        async fn delete_memo(&mut self, _id: MemoId) -> anyhow::Result<MemoId> {
            bail!("unused")
        }
    }

    #[tokio::test]
    async fn memo_list_filter_without_text_uses_search_api_with_tag_only_filter() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let services = AppServices {
            api: Box::new(FilterAwareApi {
                calls: Arc::clone(&calls),
            }),
            session_store: Box::new(InMemorySessionStore::default()),
        };
        let mut worker = CommandWorker { services };

        let ids = worker
            .load_memo_ids_for_filter(&MemoListFilter {
                tag: Some("work/rust".to_string()),
                text: None,
            })
            .await
            .unwrap();

        assert_eq!(ids, vec![9, 8]);
        assert_eq!(
            *calls.lock().expect("calls mutex poisoned"),
            vec!["search:work/rust:".to_string()]
        );
    }

    #[tokio::test]
    async fn memo_list_filter_with_text_uses_search_api() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let services = AppServices {
            api: Box::new(FilterAwareApi {
                calls: Arc::clone(&calls),
            }),
            session_store: Box::new(InMemorySessionStore::default()),
        };
        let mut worker = CommandWorker { services };

        let ids = worker
            .load_memo_ids_for_filter(&MemoListFilter {
                tag: Some("work/rust".to_string()),
                text: Some("axum".to_string()),
            })
            .await
            .unwrap();

        assert_eq!(ids, vec![9, 8]);
        assert_eq!(
            *calls.lock().expect("calls mutex poisoned"),
            vec!["search:work/rust:axum".to_string()]
        );
    }

    #[tokio::test]
    async fn memo_list_filter_without_tag_or_text_uses_empty_search_query() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let services = AppServices {
            api: Box::new(FilterAwareApi {
                calls: Arc::clone(&calls),
            }),
            session_store: Box::new(InMemorySessionStore::default()),
        };
        let mut worker = CommandWorker { services };

        let ids = worker
            .load_memo_ids_for_filter(&MemoListFilter::default())
            .await
            .unwrap();

        assert_eq!(ids, vec![9, 8]);
        assert_eq!(
            *calls.lock().expect("calls mutex poisoned"),
            vec!["search::".to_string()]
        );
    }

    struct FailingMemoListApi;

    #[async_trait]
    impl ApiPort for FailingMemoListApi {
        fn base_url_string(&self) -> String {
            String::new()
        }

        fn set_access_token(&mut self, _token: Option<String>) {}

        fn set_refresh_token(&mut self, _token: Option<String>) {}

        fn refresh_token(&self) -> Option<&str> {
            None
        }

        async fn login(&mut self, _info: UserLogin) -> anyhow::Result<Token> {
            bail!("unused")
        }

        async fn register(&mut self, _info: UserCreate) -> anyhow::Result<User> {
            bail!("unused")
        }

        async fn refresh(&mut self) -> anyhow::Result<Token> {
            bail!("unused")
        }

        async fn get_me(&mut self) -> anyhow::Result<User> {
            bail!("unused")
        }

        async fn get_stats(&mut self) -> anyhow::Result<Stats> {
            bail!("unused")
        }

        async fn get_tag_meta(&mut self) -> anyhow::Result<TreeMeta> {
            bail!("unused")
        }

        async fn search_memo_ids(
            &mut self,
            _query: &MemoSearchQuery,
        ) -> anyhow::Result<Vec<MemoId>> {
            bail!("search failed")
        }

        async fn get_memo(&mut self, _id: MemoId) -> anyhow::Result<Memo> {
            bail!("unused")
        }

        async fn get_memos_batch(&mut self, _ids: &[MemoId]) -> anyhow::Result<Vec<Memo>> {
            bail!("unused")
        }

        async fn create_memo(&mut self, _info: MemoCreate) -> anyhow::Result<MemoId> {
            bail!("unused")
        }

        async fn update_memo(&mut self, _id: MemoId, _info: MemoCreate) -> anyhow::Result<MemoId> {
            bail!("unused")
        }

        async fn delete_memo(&mut self, _id: MemoId) -> anyhow::Result<MemoId> {
            bail!("unused")
        }
    }

    #[tokio::test]
    async fn load_main_data_propagates_memo_list_errors() {
        let services = AppServices {
            api: Box::new(FailingMemoListApi),
            session_store: Box::new(InMemorySessionStore::default()),
        };
        let mut worker = CommandWorker { services };

        let err = worker
            .load_main_data(&MemoListFilter::default(), 20)
            .await
            .unwrap_err();

        assert!(err.to_string().contains("search failed"));
    }
}
