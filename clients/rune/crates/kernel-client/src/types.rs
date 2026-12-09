use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

fn de_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

fn de_map<'de, D, K, V>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
where
    D: Deserializer<'de>,
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
{
    Ok(Option::<BTreeMap<K, V>>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginAuthRequest {
    #[serde(rename = "authCode")]
    pub auth_code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captcha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remember_me: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notebook {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub sort: i64,
    #[serde(default, rename = "sortMode")]
    pub sort_mode: i64,
    #[serde(default)]
    pub closed: bool,
    #[serde(default, rename = "subFileCount")]
    pub sub_file_count: i64,
    #[serde(default, rename = "newFlashcardCount")]
    pub new_flashcard_count: i64,
    #[serde(default, rename = "dueFlashcardCount")]
    pub due_flashcard_count: i64,
    #[serde(default, rename = "flashcardCount")]
    pub flashcard_count: i64,
    #[serde(default)]
    pub encrypted: bool,
    #[serde(default)]
    pub unlocked: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNotebookRequest {
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNotebookData {
    pub notebook: Notebook,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListNotebooksData {
    #[serde(default, deserialize_with = "de_vec")]
    pub notebooks: Vec<Notebook>,
    #[serde(default, rename = "boxDocEnabled")]
    pub box_doc_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotebookRequest {
    pub notebook: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootProgressData {
    pub progress: i32,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDocsByPathRequest {
    pub notebook: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_list_count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_hidden: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileTreeFile {
    pub path: String,
    pub name: String,
    #[serde(default, rename = "titleEmpty")]
    pub title_empty: bool,
    #[serde(default, rename = "titleFormat")]
    pub title_format: String,
    #[serde(default, rename = "titleRevision")]
    pub title_revision: String,
    #[serde(default, rename = "specTooNew")]
    pub spec_too_new: bool,
    #[serde(default)]
    pub icon: String,
    #[serde(default, rename = "name1")]
    pub name1: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub memo: String,
    #[serde(default)]
    pub bookmark: String,
    pub id: String,
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub size: u64,
    #[serde(default, rename = "hSize")]
    pub h_size: String,
    #[serde(default)]
    pub mtime: i64,
    #[serde(default)]
    pub ctime: i64,
    #[serde(default, rename = "hMtime")]
    pub h_mtime: String,
    #[serde(default, rename = "hCtime")]
    pub h_ctime: String,
    #[serde(default)]
    pub sort: i64,
    #[serde(default, rename = "subFileCount")]
    pub sub_file_count: i64,
    #[serde(default, rename = "childrenSortMode")]
    pub children_sort_mode: Option<i32>,
    #[serde(default, rename = "newFlashcardCount")]
    pub new_flashcard_count: i64,
    #[serde(default, rename = "dueFlashcardCount")]
    pub due_flashcard_count: i64,
    #[serde(default, rename = "flashcardCount")]
    pub flashcard_count: i64,
    #[serde(default, deserialize_with = "de_vec")]
    pub children: Vec<FileTreeFile>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDocsByPathData {
    #[serde(rename = "box")]
    pub box_id: String,
    pub path: String,
    #[serde(default, deserialize_with = "de_vec")]
    pub files: Vec<FileTreeFile>,
    #[serde(default, rename = "effectiveSortMode")]
    pub effective_sort_mode: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocWithMdRequest {
    pub notebook: String,
    pub path: String,
    pub markdown: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetDocRequest {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notebook: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_doc_info: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetDocData {
    pub id: String,
    #[serde(default)]
    pub mode: i32,
    #[serde(default, rename = "parentID")]
    pub parent_id: String,
    #[serde(default, rename = "parent2ID")]
    pub parent2_id: String,
    #[serde(default, rename = "rootID")]
    pub root_id: String,
    #[serde(default, rename = "type")]
    pub doc_type: String,
    #[serde(default)]
    pub content: String,
    #[serde(default, rename = "blockCount")]
    pub block_count: i64,
    #[serde(default)]
    pub eof: bool,
    #[serde(default)]
    pub scroll: bool,
    #[serde(default, rename = "box")]
    pub box_id: String,
    #[serde(default)]
    pub path: String,
    #[serde(default, rename = "isSyncing")]
    pub is_syncing: bool,
    #[serde(default, rename = "isBacklinkExpand")]
    pub is_backlink_expand: bool,
    #[serde(default, deserialize_with = "de_vec")]
    pub keywords: Vec<String>,
    #[serde(default, rename = "headingNumbers", deserialize_with = "de_map")]
    pub heading_numbers: BTreeMap<String, String>,
    #[serde(default, rename = "publishAccessRequired")]
    pub publish_access_required: bool,
    #[serde(default, rename = "docInfo")]
    pub doc_info: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockKramdownRequest {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notebook: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockKramdownData {
    pub id: String,
    pub kramdown: String,
}

/// 操作数据保留为 JSON，以覆盖内核持续增加的事务动作及其专用负载。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub action: String,
    #[serde(default)]
    pub data: Value,
    #[serde(default)]
    pub id: String,
    #[serde(default, rename = "rootID")]
    pub root_id: String,
    #[serde(default, rename = "parentID")]
    pub parent_id: String,
    #[serde(default, rename = "previousID")]
    pub previous_id: String,
    #[serde(default, rename = "nextID")]
    pub next_id: String,
    #[serde(default, rename = "retData")]
    pub ret_data: Value,
    #[serde(default, rename = "blockIDs", deserialize_with = "de_vec")]
    pub block_ids: Vec<String>,
    #[serde(default, rename = "blockID")]
    pub block_id: String,
    #[serde(default, rename = "srcIDs", deserialize_with = "de_vec")]
    pub src_ids: Vec<String>,
    #[serde(default, rename = "avID")]
    pub av_id: String,
    #[serde(default, rename = "keyID")]
    pub key_id: String,
    #[serde(default, rename = "rowID")]
    pub row_id: String,
    #[serde(default, deserialize_with = "de_map")]
    pub context: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    #[serde(default)]
    pub timestamp: i64,
    #[serde(default, rename = "doOperations", deserialize_with = "de_vec")]
    pub do_operations: Vec<Operation>,
    #[serde(default, rename = "undoOperations", deserialize_with = "de_vec")]
    pub undo_operations: Vec<Operation>,
}

impl Transaction {
    /// 内核不会为 API 客户端补逆操作，写事务必须显式提供可撤销路径。
    pub fn require_undo(self) -> Result<Self, crate::KernelError> {
        if self.undo_operations.is_empty() {
            return Err(crate::KernelError::Protocol {
                message: "transaction undoOperations must not be empty".into(),
            });
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformTransactionsRequest {
    pub transactions: Vec<Transaction>,
    #[serde(rename = "reqId")]
    pub req_id: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionHistoryRequest {
    #[serde(rename = "rootID")]
    pub root_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionHistoryApplied {
    #[serde(default, rename = "doOperations", deserialize_with = "de_vec")]
    pub do_operations: Vec<Operation>,
    #[serde(default, rename = "undoOperations", deserialize_with = "de_vec")]
    pub undo_operations: Vec<Operation>,
    #[serde(default, rename = "mutatedRootIDs", deserialize_with = "de_vec")]
    pub mutated_root_ids: Vec<String>,
    #[serde(default, rename = "canUndo")]
    pub can_undo: bool,
    #[serde(default, rename = "canRedo")]
    pub can_redo: bool,
    #[serde(default, rename = "isUndo")]
    pub is_undo: bool,
}

/// 撤销/重做响应有三种互斥形状，不能用单个普通结构体表示。
#[derive(Debug, Clone, PartialEq)]
pub enum TransactionHistoryResult {
    Empty { can_undo: bool, can_redo: bool },
    Failed { failed: bool, msg: String },
    Applied(TransactionHistoryApplied),
}

impl Serialize for TransactionHistoryResult {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Empty { can_undo, can_redo } => serde_json::json!({
                "canUndo": can_undo, "canRedo": can_redo
            })
            .serialize(serializer),
            Self::Failed { failed, msg } => {
                serde_json::json!({ "failed": failed, "msg": msg }).serialize(serializer)
            }
            Self::Applied(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for TransactionHistoryResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value.get("failed").and_then(Value::as_bool).is_some() {
            #[derive(Deserialize)]
            struct Failed {
                failed: bool,
                msg: String,
            }
            let failed: Failed = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
            return Ok(Self::Failed {
                failed: failed.failed,
                msg: failed.msg,
            });
        }
        if value.get("doOperations").is_some() {
            return serde_json::from_value(value)
                .map(Self::Applied)
                .map_err(serde::de::Error::custom);
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Empty {
            can_undo: bool,
            can_redo: bool,
        }
        let empty: Empty = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
        Ok(Self::Empty {
            can_undo: empty.can_undo,
            can_redo: empty.can_redo,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoStateRequest {
    #[serde(rename = "rootID")]
    pub root_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoState {
    #[serde(rename = "canUndo")]
    pub can_undo: bool,
    #[serde(rename = "canRedo")]
    pub can_redo: bool,
    #[serde(default, rename = "peekMutatedRootIDs", deserialize_with = "de_vec")]
    pub peek_mutated_root_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullTextSearchBlockRequest {
    #[serde(default)]
    pub query: String,
    #[serde(
        default,
        rename = "types",
        deserialize_with = "de_map",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub types: BTreeMap<String, bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_by: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notebook: Option<String>,
    #[serde(
        default,
        rename = "searchHPath",
        skip_serializing_if = "Option::is_none"
    )]
    pub search_h_path: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchBlock {
    #[serde(default, rename = "box")]
    pub box_id: String,
    #[serde(default)]
    pub path: String,
    #[serde(default, rename = "hPath")]
    pub h_path: String,
    pub id: String,
    #[serde(default, rename = "rootID")]
    pub root_id: String,
    #[serde(default, rename = "parentID")]
    pub parent_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub memo: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub fcontent: String,
    #[serde(default)]
    pub markdown: String,
    #[serde(default)]
    pub folded: bool,
    #[serde(default, rename = "type")]
    pub block_type: String,
    #[serde(default, rename = "subType")]
    pub sub_type: String,
    #[serde(default, rename = "refText")]
    pub ref_text: String,
    #[serde(default, deserialize_with = "de_vec")]
    pub refs: Vec<SearchBlock>,
    #[serde(default, rename = "defID")]
    pub def_id: String,
    #[serde(default, rename = "defPath")]
    pub def_path: String,
    #[serde(default, deserialize_with = "de_map")]
    pub ial: BTreeMap<String, String>,
    #[serde(default, deserialize_with = "de_vec")]
    pub children: Vec<SearchBlock>,
    #[serde(default)]
    pub depth: i64,
    #[serde(default)]
    pub count: i64,
    #[serde(default, rename = "refCount")]
    pub ref_count: i64,
    #[serde(default)]
    pub sort: i64,
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub updated: String,
    #[serde(default, rename = "riffCardID")]
    pub riff_card_id: String,
    #[serde(default)]
    pub riff_card: Option<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullTextSearchBlockData {
    #[serde(default, deserialize_with = "de_vec")]
    pub blocks: Vec<SearchBlock>,
    #[serde(default, rename = "matchedBlockCount")]
    pub matched_block_count: i64,
    #[serde(default, rename = "matchedRootCount")]
    pub matched_root_count: i64,
    #[serde(default, rename = "pageCount")]
    pub page_count: i64,
    #[serde(default, rename = "docMode")]
    pub doc_mode: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionPushContext {
    #[serde(default, rename = "rootIDs", deserialize_with = "de_vec")]
    pub root_ids: Vec<String>,
    #[serde(default, rename = "undoState", deserialize_with = "de_map")]
    pub undo_state: BTreeMap<String, UndoState>,
}
