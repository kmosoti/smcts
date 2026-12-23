//! Metamath database parser. Statements are stored in file order, so a proof may only cite
//! statements with a smaller index.

use super::tokens::Tokens;
use std::collections::{BTreeMap, BTreeSet};

pub type Sym = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StmtKind {
    Floating,
    Essential,
    Axiom,
    Theorem,
}

#[derive(Debug, Clone)]
pub struct Statement {
    pub label: String,
    pub kind: StmtKind,
    /// Full expression including the leading typecode.
    pub expr: Vec<Sym>,
    /// Mandatory hypotheses in database order (assertions only).
    pub hyps: Vec<usize>,
    /// Mandatory distinct-variable pairs, smaller symbol first (assertions only).
    pub dv: Vec<(Sym, Sym)>,
    /// Every distinct-variable pair in scope, needed to check proofs with dummy variables.
    pub scope_dv: BTreeSet<(Sym, Sym)>,
    /// First statement index at which a hypothesis is no longer in scope.
    pub scope_end: usize,
    proof: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbError {
    pub at: String,
    pub reason: &'static str,
}

#[derive(Debug, Clone)]
pub struct Database {
    source: String,
    pub symbols: Vec<String>,
    pub is_var: Vec<bool>,
    symbol_ids: BTreeMap<String, Sym>,
    pub statements: Vec<Statement>,
    labels: BTreeMap<String, usize>,
}

#[derive(Default)]
struct Scope {
    vars: Vec<Sym>,
    hyps: Vec<usize>,
    dvs: Vec<(Sym, Sym)>,
}

struct Builder {
    db: Database,
    scopes: Vec<Scope>,
}

fn err(at: &str, reason: &'static str) -> DbError {
    DbError {
        at: at.to_string(),
        reason,
    }
}

fn valid_label(label: &str) -> bool {
    label
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

impl Builder {
    fn active_var(&self, s: Sym) -> bool {
        self.scopes.iter().any(|sc| sc.vars.contains(&s))
    }

    fn floating_of(&self, v: Sym) -> Option<usize> {
        self.scopes
            .iter()
            .flat_map(|sc| sc.hyps.iter().copied())
            .find(|&h| {
                let st = &self.db.statements[h];
                st.kind == StmtKind::Floating && st.expr[1] == v
            })
    }

    fn declare(&mut self, tok: &str, var: bool) -> Result<(), DbError> {
        if tok.contains('$') {
            return Err(err(tok, "math symbol contains `$`"));
        }
        if let Some(&id) = self.db.symbol_ids.get(tok) {
            if !var || !self.db.is_var[id as usize] || self.active_var(id) {
                return Err(err(tok, "symbol already declared"));
            }
            self.scope().vars.push(id);
            return Ok(());
        }
        let id = self.db.symbols.len() as Sym;
        self.db.symbols.push(tok.to_string());
        self.db.is_var.push(var);
        self.db.symbol_ids.insert(tok.to_string(), id);
        if var {
            self.scope().vars.push(id);
        }
        Ok(())
    }

    fn scope(&mut self) -> &mut Scope {
        self.scopes
            .last_mut()
            .expect("outermost scope is permanent")
    }

    fn expr(&self, toks: &[&str]) -> Result<Vec<Sym>, DbError> {
        let mut out = Vec::with_capacity(toks.len());
        for tok in toks {
            let id = self
                .db
                .symbol_ids
                .get(*tok)
                .copied()
                .ok_or_else(|| err(tok, "undeclared symbol"))?;
            if self.db.is_var[id as usize] && !self.active_var(id) {
                return Err(err(tok, "variable not active"));
            }
            out.push(id);
        }
        match out.first() {
            Some(&t) if !self.db.is_var[t as usize] => Ok(out),
            _ => Err(err(
                &toks.join(" "),
                "expression must start with a constant",
            )),
        }
    }

    fn frame(&self, expr: &[Sym]) -> Result<(Vec<usize>, BTreeSet<Sym>), DbError> {
        let db = &self.db;
        let is_var = |s: &Sym| db.is_var[*s as usize];
        let mut used: BTreeSet<Sym> = expr.iter().copied().filter(is_var).collect();
        let active: Vec<usize> = self.scopes.iter().flat_map(|s| s.hyps.clone()).collect();
        for &h in &active {
            if db.statements[h].kind == StmtKind::Essential {
                used.extend(db.statements[h].expr.iter().copied().filter(is_var));
            }
        }
        for &v in &used {
            if self.floating_of(v).is_none() {
                return Err(err(&db.symbols[v as usize], "variable has no active $f"));
            }
        }
        let hyps = active
            .into_iter()
            .filter(|&h| {
                let st = &db.statements[h];
                st.kind == StmtKind::Essential || used.contains(&st.expr[1])
            })
            .collect();
        Ok((hyps, used))
    }

    fn add(
        &mut self,
        label: &str,
        kind: StmtKind,
        body: &[&str],
        proof: (usize, usize),
    ) -> Result<(), DbError> {
        if !valid_label(label) || self.db.symbol_ids.contains_key(label) {
            return Err(err(label, "invalid label"));
        }
        let expr = self.expr(body)?;
        let idx = self.db.statements.len();
        if self.db.labels.insert(label.to_string(), idx).is_some() {
            return Err(err(label, "duplicate label"));
        }
        let is_hyp = matches!(kind, StmtKind::Floating | StmtKind::Essential);
        if kind == StmtKind::Floating
            && (expr.len() != 2
                || !self.db.is_var[expr[1] as usize]
                || self.floating_of(expr[1]).is_some())
        {
            return Err(err(label, "malformed or repeated $f"));
        }
        let (mut hyps, mut dv, mut scope_dv) = (Vec::new(), Vec::new(), BTreeSet::new());
        if is_hyp {
            self.scope().hyps.push(idx);
        } else {
            let (h, used) = self.frame(&expr)?;
            hyps = h;
            scope_dv = self.scopes.iter().flat_map(|s| s.dvs.clone()).collect();
            dv = scope_dv
                .iter()
                .copied()
                .filter(|(a, b)| used.contains(a) && used.contains(b))
                .collect();
        }
        self.db.statements.push(Statement {
            label: label.to_string(),
            kind,
            expr,
            hyps,
            dv,
            scope_dv,
            scope_end: usize::MAX,
            proof,
        });
        Ok(())
    }

    fn statement(
        &mut self,
        kw: &str,
        label: Option<&str>,
        body: &[&str],
        start: usize,
        toks: &mut Tokens<'_>,
    ) -> Result<(), DbError> {
        let label = label.unwrap_or_default();
        match kw {
            "$c" if self.scopes.len() > 1 => Err(err("$c", "constant declared in inner scope")),
            "$c" | "$v" => body.iter().try_for_each(|t| self.declare(t, kw == "$v")),
            "$d" => {
                let mut vars = Vec::new();
                for t in body {
                    match self.db.symbol_ids.get(*t) {
                        Some(&v) if self.active_var(v) && !vars.contains(&v) => vars.push(v),
                        _ => return Err(err(t, "malformed $d")),
                    }
                }
                vars.sort_unstable();
                for (i, &a) in vars.iter().enumerate() {
                    let pairs = vars[i + 1..].iter().map(|&b| (a, b));
                    self.scope().dvs.extend(pairs);
                }
                Ok(())
            }
            "$f" => self.add(label, StmtKind::Floating, body, (0, 0)),
            "$e" => self.add(label, StmtKind::Essential, body, (0, 0)),
            "$a" => self.add(label, StmtKind::Axiom, body, (0, 0)),
            _ => {
                let end = toks
                    .find(|&(_, t)| t == "$.")
                    .ok_or_else(|| err(label, "unterminated proof"))?
                    .0;
                self.add(label, StmtKind::Theorem, body, (start, end))
            }
        }
    }

    fn close_scope(&mut self) -> Result<(), DbError> {
        if self.scopes.len() < 2 {
            return Err(err("$}", "unbalanced scope"));
        }
        let end = self.db.statements.len();
        for h in self.scopes.pop().unwrap_or_default().hyps {
            self.db.statements[h].scope_end = end;
        }
        Ok(())
    }
}

impl Database {
    /// # Errors
    /// Returns the first structural problem found. Proofs are not checked here.
    pub fn parse(source: &str) -> Result<Self, DbError> {
        let mut b = Builder {
            db: Self {
                source: source.to_string(),
                symbols: Vec::new(),
                is_var: Vec::new(),
                symbol_ids: BTreeMap::new(),
                statements: Vec::new(),
                labels: BTreeMap::new(),
            },
            scopes: vec![Scope::default()],
        };
        let mut toks = Tokens::new(source);
        let mut label: Option<&str> = None;
        while let Some((_, tok)) = toks.next() {
            if !tok.starts_with('$') {
                if label.replace(tok).is_some() {
                    return Err(err(tok, "two labels in a row"));
                }
                continue;
            }
            let labelled = matches!(tok, "$f" | "$e" | "$a" | "$p");
            if labelled != label.is_some() {
                return Err(err(label.unwrap_or(tok), "label missing or misplaced"));
            }
            match tok {
                "${" => b.scopes.push(Scope::default()),
                "$}" => b.close_scope()?,
                "$c" | "$v" | "$d" | "$f" | "$e" | "$a" | "$p" => {
                    let stop = if tok == "$p" { "$=" } else { "$." };
                    let mut body = Vec::new();
                    let mut end = None;
                    for (at, t) in toks.by_ref() {
                        if t == stop {
                            end = Some(at + stop.len());
                            break;
                        }
                        if t.starts_with('$') {
                            return Err(err(label.unwrap_or(t), "unexpected keyword"));
                        }
                        body.push(t);
                    }
                    let start = end.ok_or_else(|| err(tok, "unterminated statement"))?;
                    b.statement(tok, label.take(), &body, start, &mut toks)?;
                }
                _ => return Err(err(tok, "unsupported keyword")),
            }
        }
        if toks.unclosed_comment || label.is_some() || b.scopes.len() != 1 {
            return Err(err("end of file", "unclosed comment, label or scope"));
        }
        Ok(b.db)
    }

    #[must_use]
    pub fn find(&self, label: &str) -> Option<usize> {
        self.labels.get(label).copied()
    }

    #[must_use]
    pub fn symbol(&self, name: &str) -> Option<Sym> {
        self.symbol_ids.get(name).copied()
    }

    pub fn proof_tokens(&self, idx: usize) -> impl Iterator<Item = &str> {
        let (a, b) = self.statements[idx].proof;
        Tokens::new(&self.source[a..b]).map(|(_, t)| t)
    }

    #[must_use]
    pub fn render(&self, expr: &[Sym]) -> String {
        let names: Vec<&str> = expr
            .iter()
            .map(|&s| self.symbols[s as usize].as_str())
            .collect();
        names.join(" ")
    }
}
