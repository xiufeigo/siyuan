use std::sync::atomic::{AtomicU32, Ordering};

use rune::TextEdit;

/// 笔记本、文档、段落的标识。三者不能混用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotebookId(pub(crate) u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocId(pub(crate) u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockId(pub(crate) u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub id: BlockId,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doc {
    pub id: DocId,
    pub title: String,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notebook {
    pub id: NotebookId,
    pub name: String,
    pub docs: Vec<Doc>,
}

/// 窄窗口的返回栈。宽窗口同时显示资料库和正文，不读这个值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Library,
    Document,
}

/// 进程内的笔记本，不读内核数据目录。`draft` 是正文底部还没记下的段落。
pub struct App {
    pub notebooks: Vec<Notebook>,
    pub selected: NotebookId,
    pub open_doc: Option<DocId>,
    pub pane: Pane,
    next_doc: u32,
    next_block: u32,
    pub draft: TextEdit,
    /// 最近一帧的窗口宽度。返回键用它判断现在是不是窄布局。
    width_bits: AtomicU32,
}

impl App {
    pub fn sample() -> Self {
        Self {
            notebooks: vec![Notebook {
                id: NotebookId(1),
                name: "每日".to_string(),
                docs: vec![
                    Doc {
                        id: DocId(1),
                        title: "起床".to_string(),
                        blocks: vec![Block {
                            id: BlockId(1),
                            text: "先写下一件要做的事".to_string(),
                        }],
                    },
                    Doc {
                        id: DocId(2),
                        title: "客户端".to_string(),
                        blocks: vec![Block {
                            id: BlockId(2),
                            text: "同一份界面跑在 Windows 和 Android 上".to_string(),
                        }],
                    },
                ],
            }],
            selected: NotebookId(1),
            open_doc: None,
            pane: Pane::Library,
            next_doc: 3,
            next_block: 3,
            draft: TextEdit::new(""),
            width_bits: AtomicU32::new(0),
        }
    }

    pub fn note_width(&self, width: f32) {
        self.width_bits.store(width.to_bits(), Ordering::Relaxed);
    }

    pub fn width(&self) -> f32 {
        f32::from_bits(self.width_bits.load(Ordering::Relaxed))
    }

    pub fn doc(&self, id: DocId) -> Option<&Doc> {
        self.notebooks
            .iter()
            .flat_map(|notebook| notebook.docs.iter())
            .find(|doc| doc.id == id)
    }

    fn doc_mut(&mut self, id: DocId) -> Option<&mut Doc> {
        self.notebooks
            .iter_mut()
            .flat_map(|notebook| notebook.docs.iter_mut())
            .find(|doc| doc.id == id)
    }

    fn push_block(&mut self, doc_id: DocId, id: BlockId, text: String) -> bool {
        let Some(doc) = self.doc_mut(doc_id) else {
            return false;
        };
        doc.blocks.push(Block { id, text });
        true
    }

    fn selected_mut(&mut self) -> &mut Notebook {
        let id = self.selected;
        self.notebooks
            .iter_mut()
            .find(|notebook| notebook.id == id)
            .expect("selected notebook")
    }

    pub fn open(&mut self, id: DocId) {
        self.open_doc = Some(id);
        self.pane = Pane::Document;
    }

    pub fn back(&mut self) {
        self.pane = Pane::Library;
    }

    pub fn new_doc(&mut self) {
        let id = DocId(self.next_doc);
        self.next_doc += 1;
        self.selected_mut().docs.push(Doc {
            id,
            title: "未命名".to_string(),
            blocks: Vec::new(),
        });
        self.open(id);
    }

    pub fn commit_draft(&mut self) {
        let text = self.draft.text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let Some(doc_id) = self.open_doc else {
            return;
        };
        let id = BlockId(self.next_block);
        if self.push_block(doc_id, id, text) {
            self.next_block += 1;
            self.draft.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_draft_adds_nothing() {
        let mut app = App::sample();
        app.open(DocId(1));
        app.draft.replace_text("   ");
        app.commit_draft();
        assert_eq!(app.doc(DocId(1)).unwrap().blocks.len(), 1);
        assert_eq!(app.draft.text, "   ");
    }

    #[test]
    fn commit_appends_one_block_and_clears_the_draft() {
        let mut app = App::sample();
        app.open(DocId(1));
        app.draft.replace_text("  第二段  ");
        app.commit_draft();
        let blocks = &app.doc(DocId(1)).unwrap().blocks;
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[1].text, "第二段");
        assert!(app.draft.text.is_empty());
    }
}
