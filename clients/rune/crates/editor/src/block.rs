use rune::edit::EditOutcome;
use rune::{Ime, Key, KeyEvent, TextEdit};

/// 普通键入停顿超过此时间后开始新事务。
pub const TYPING_BREAK_SECONDS: f64 = 0.6;
/// 与 rune-edit 的 HISTORY_STEPS 对齐，避免事务标记指向已逐出的历史。
const MAX_TRANSACTION_STEPS: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputKind {
    Typing,
    Other,
    Ime,
}

#[derive(Debug)]
struct Transaction {
    /// 本事务包含的 TextEdit 底层 undo 步数。
    steps: usize,
}

/// 一个块的文本、组合状态和事务粒度 undo 标记。
///
/// preedit 只存在于 TextEdit 的显示状态，不产生事务。IME Commit 包成一个 undo_group，
/// 普通键入在 600ms 停顿、方向键、失焦或 undo/redo 处断点；同一节奏窗共享一个事务标记。
/// TextEdit 仍提供 128 步/约 1MiB 的有界历史，本层只记录每笔事务跨了几个底层步骤。
#[derive(Debug)]
pub struct BlockEdit {
    edit: TextEdit,
    transactions: Vec<Transaction>,
    redo: Vec<Transaction>,
    burst: Option<(f64, InputKind)>,
    next_kind: InputKind,
}

impl Default for BlockEdit {
    fn default() -> Self {
        Self::new("")
    }
}

impl BlockEdit {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            edit: TextEdit::new(text).with_return_inserts_newline(true),
            transactions: Vec::new(),
            redo: Vec::new(),
            burst: None,
            next_kind: InputKind::Other,
        }
    }

    pub fn text_edit(&self) -> &TextEdit {
        &self.edit
    }

    pub fn text(&self) -> &str {
        &self.edit.text
    }

    pub fn is_composing(&self) -> bool {
        self.edit.is_composing()
    }

    /// 已提交且可 undo 的事务数。
    pub fn transaction_len(&self) -> usize {
        self.transactions.len()
    }

    /// 按当前时钟结束已超时的普通键入节奏窗。
    pub fn flush_typing(&mut self, now: f64) {
        if self
            .burst
            .is_some_and(|(start, _)| now - start >= TYPING_BREAK_SECONDS)
        {
            self.burst = None;
        }
    }

    /// 视图在按键进入 TextEdit 前调用，用于识别普通键入节奏和事务种类。
    fn before_key(&mut self, key: &KeyEvent, now: f64) {
        self.flush_typing(now);
        self.next_kind = if matches!(key.key, Key::Command('z' | 'y')) {
            InputKind::Other
        } else if matches!(key.key, Key::Text(_)) && !key.is_command_chord() {
            InputKind::Typing
        } else {
            InputKind::Other
        };
        if self.next_kind == InputKind::Other {
            self.burst = None;
        }
    }

    /// TextEdit 已处理一个按键；拦截事务级 undo/redo，其余记录实际发生的历史变化。
    pub fn key(&mut self, key: &KeyEvent, now: f64) -> EditOutcome {
        if matches!(key.key, Key::Command('z')) {
            self.undo();
            return EditOutcome::default();
        }
        if matches!(key.key, Key::Command('y')) {
            self.redo();
            return EditOutcome::default();
        }
        self.before_key(key, now);
        let before = self.edit.history_len().0;
        let outcome = self.edit.key(key, None);
        let steps = self.edit.history_len().0 - before;
        if steps > 0 {
            self.record_steps(steps, self.next_kind, now);
        }
        // 每个按键单独成为底层步骤，事务边界由标记组合；避免 IME Commit 并入键入 run。
        self.edit.break_history_group();
        outcome
    }

    /// 处理平台 IME 事件。Commit 始终是一笔独立事务，preedit 不写文本也不写历史。
    pub fn ime(&mut self, event: &Ime, now: f64) {
        self.flush_typing(now);
        match event {
            Ime::Preedit(_, _, _) => {
                self.burst = None;
                self.edit.ime(event);
            }
            Ime::Commit(_) => {
                let before = self.edit.history_len().0;
                self.edit.undo_group(|edit| edit.ime(event));
                let steps = self.edit.history_len().0 - before;
                if steps > 0 {
                    self.record_steps(steps, InputKind::Ime, now);
                }
                self.burst = None;
            }
            Ime::Select(_) => {
                self.burst = None;
                self.edit.ime(event);
            }
            Ime::Enabled => {}
            Ime::Disabled => self.cancel_composition(),
        }
    }

    pub fn paste(&mut self, text: &str, now: f64) {
        self.flush_typing(now);
        self.burst = None;
        let before = self.edit.history_len().0;
        self.edit.undo_group(|edit| {
            edit.paste(text);
        });
        let steps = self.edit.history_len().0 - before;
        if steps > 0 {
            self.record_steps(steps, InputKind::Other, now);
        }
    }

    pub fn undo(&mut self) {
        if self.edit.is_composing() {
            self.edit.cancel_composition();
            self.burst = None;
            return;
        }
        let Some(transaction) = self.transactions.pop() else {
            return;
        };
        for _ in 0..transaction.steps {
            if self.edit.history_len().0 == 0 {
                break;
            }
            self.edit.undo();
        }
        self.redo.push(transaction);
        self.burst = None;
        self.next_kind = InputKind::Other;
    }

    pub fn redo(&mut self) {
        let Some(transaction) = self.redo.pop() else {
            return;
        };
        for _ in 0..transaction.steps {
            if self.edit.history_len().1 == 0 {
                break;
            }
            self.edit.redo();
        }
        self.transactions.push(transaction);
        self.burst = None;
        self.next_kind = InputKind::Other;
    }

    pub fn cancel_composition(&mut self) {
        self.edit.cancel_composition();
        self.burst = None;
    }

    fn record_steps(&mut self, steps: usize, kind: InputKind, now: f64) {
        if self.edit.history_len().1 > 0 {
            self.redo.clear();
        }
        if kind == InputKind::Typing
            && let Some((start, InputKind::Typing)) = self.burst
            && now - start < TYPING_BREAK_SECONDS
        {
            if let Some(last) = self.transactions.last_mut() {
                last.steps += steps;
            }
            self.trim_to_history_bound();
            return;
        }
        self.transactions.push(Transaction { steps });
        self.burst = (kind == InputKind::Typing).then_some((now, kind));
        self.trim_to_history_bound();
    }

    fn trim_to_history_bound(&mut self) {
        let mut retained = self
            .transactions
            .iter()
            .map(|transaction| transaction.steps)
            .sum::<usize>();
        while retained > MAX_TRANSACTION_STEPS && !self.transactions.is_empty() {
            let first = &mut self.transactions[0];
            let excess = retained - MAX_TRANSACTION_STEPS;
            if first.steps > excess {
                first.steps -= excess;
                retained = MAX_TRANSACTION_STEPS;
            } else {
                retained -= first.steps;
                self.transactions.remove(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Mods;

    fn text_key(text: &str) -> KeyEvent {
        KeyEvent {
            key: Key::Text(text.into()),
            mods: Mods::default(),
        }
    }

    fn command(c: char) -> KeyEvent {
        KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                ..Mods::default()
            },
        }
    }

    #[test]
    fn ascii_burst_is_one_transaction_and_undo_redo_is_exact() {
        let mut block = BlockEdit::new("");
        for (i, ch) in "hello".chars().enumerate() {
            block.key(&text_key(&ch.to_string()), i as f64 * 0.05);
        }
        assert_eq!(block.text(), "hello");
        assert_eq!(block.transaction_len(), 1, "节奏窗内五次按键合并为一笔");
        assert_eq!(
            block.text_edit().history_len(),
            (5, 0),
            "TextEdit 保留五个底层步骤"
        );
        block.key(&command('z'), 1.0);
        assert_eq!(block.text(), "", "一次 undo 必须移除整段 hello");
        assert_eq!(block.transaction_len(), 0);
        block.key(&command('y'), 1.1);
        assert_eq!(block.text(), "hello", "一次 redo 必须恢复整段 hello");
        assert_eq!(block.transaction_len(), 1);
    }

    #[test]
    fn ime_preedit_commit_is_one_transaction_with_one_undo() {
        let mut block = BlockEdit::new("前");
        block.ime(&Ime::Preedit("ni".into(), None, Vec::new()), 0.1);
        assert_eq!(block.text(), "前", "preedit 不写正文");
        assert_eq!(
            block.text_edit().preedit().map(|(text, _)| text),
            Some("ni")
        );
        assert_eq!(block.transaction_len(), 0, "preedit 不产生事务");
        block.ime(&Ime::Preedit("你好".into(), None, Vec::new()), 0.2);
        assert_eq!(
            block.text_edit().preedit().map(|(text, _)| text),
            Some("你好")
        );
        block.ime(&Ime::Commit("你好".into()), 0.3);
        assert_eq!(block.text(), "前你好");
        assert!(!block.is_composing());
        assert_eq!(
            block.transaction_len(),
            1,
            "两次 preedit 加一次 commit 只记一笔"
        );
        assert_eq!(
            block.text_edit().history_len(),
            (1, 0),
            "commit 被 undo_group 包成一步"
        );
        block.undo();
        assert_eq!(block.text(), "前", "一次 undo 不多不少地移除你好");
        block.redo();
        assert_eq!(block.text(), "前你好");
    }

    #[test]
    fn ime_commit_after_ascii_starts_a_separate_transaction() {
        let mut block = BlockEdit::new("");
        block.key(&text_key("a"), 0.1);
        block.ime(&Ime::Preedit("ni".into(), None, Vec::new()), 0.2);
        block.ime(&Ime::Commit("你".into()), 0.3);
        assert_eq!(block.transaction_len(), 2);
        block.undo();
        assert_eq!(block.text(), "a", "IME 不能并入先前的 ASCII 事务");
        block.undo();
        assert_eq!(block.text(), "");
    }

    #[test]
    fn undo_during_composition_cancels_only_preedit_then_undoes_committed_text() {
        let mut block = BlockEdit::new("");
        block.ime(&Ime::Commit("甲".into()), 0.1);
        block.ime(&Ime::Preedit("乙".into(), None, Vec::new()), 0.2);
        block.undo();
        assert_eq!(block.text(), "甲", "组合中 undo 只取消 preedit");
        assert!(!block.is_composing());
        assert_eq!(block.transaction_len(), 1, "取消组合不消耗已提交事务");
        block.undo();
        assert_eq!(block.text(), "", "第二次 undo 才移除已提交文本");
    }

    #[test]
    fn arrow_during_composition_keeps_preedit_and_commit_does_not_lose_text() {
        let mut block = BlockEdit::new("A");
        block.ime(&Ime::Preedit("你好".into(), None, Vec::new()), 0.1);
        block.key(
            &KeyEvent {
                key: Key::Left,
                mods: Mods::default(),
            },
            0.2,
        );
        assert!(block.is_composing(), "方向键不能清掉组合");
        assert_eq!(block.text(), "A");
        block.ime(&Ime::Commit("你好".into()), 0.3);
        assert_eq!(
            block.text(),
            "你好A",
            "提交必须保留原字符并遵循移动后的光标"
        );
        assert!(!block.is_composing());
    }

    #[test]
    fn typing_pause_and_navigation_create_distinct_transactions() {
        let mut block = BlockEdit::new("");
        block.key(&text_key("a"), 0.1);
        block.key(&text_key("b"), 0.8);
        assert_eq!(block.transaction_len(), 2, "600ms 停顿拆分事务");
        block.undo();
        assert_eq!(block.text(), "a");
        block.redo();
        assert_eq!(block.text(), "ab");
        block.key(
            &KeyEvent {
                key: Key::Left,
                mods: Mods::default(),
            },
            0.9,
        );
        block.key(&text_key("c"), 1.0);
        assert_eq!(block.transaction_len(), 3, "方向键结束键入节奏");
        block.undo();
        assert_eq!(block.text(), "ab");
    }

    #[test]
    fn empty_commit_records_nothing_and_new_edit_clears_redo() {
        let mut block = BlockEdit::new("");
        block.ime(&Ime::Commit(String::new()), 0.1);
        assert_eq!(block.transaction_len(), 0);
        block.ime(&Ime::Commit("甲".into()), 0.2);
        block.undo();
        block.ime(&Ime::Commit("乙".into()), 0.3);
        assert_eq!(block.text(), "乙");
        block.redo();
        assert_eq!(block.text(), "乙", "新事务必须清空旧 redo");
    }

    #[test]
    fn bounded_text_edit_history_still_undoes_the_latest_transaction() {
        let mut block = BlockEdit::new("");
        for i in 0..130 {
            block.key(&text_key("x"), i as f64);
        }
        assert_eq!(block.text().len(), 130);
        assert_eq!(block.text_edit().history_len().0, 128, "底层历史保持有界");
        block.undo();
        assert_eq!(block.text().len(), 129, "最新一笔仍可撤销");
        block.redo();
        assert_eq!(block.text().len(), 130);
    }
}
