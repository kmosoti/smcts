//! Whitespace tokenizer for Metamath sources.

/// Token iterator that skips `$( ... $)` comments and reports byte offsets.
#[derive(Clone)]
pub(super) struct Tokens<'a> {
    src: &'a str,
    pos: usize,
    pub(super) unclosed_comment: bool,
}

impl<'a> Tokens<'a> {
    pub(super) fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            unclosed_comment: false,
        }
    }

    fn raw(&mut self) -> Option<(usize, &'a str)> {
        let bytes = self.src.as_bytes();
        while self.pos < bytes.len() && bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        let start = self.pos;
        while self.pos < bytes.len() && !bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        (start < self.pos).then(|| (start, &self.src[start..self.pos]))
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let tok = self.raw()?;
            if tok.1 != "$(" {
                return Some(tok);
            }
            loop {
                match self.raw() {
                    Some((_, "$)")) => break,
                    Some(_) => {}
                    None => {
                        self.unclosed_comment = true;
                        return None;
                    }
                }
            }
        }
    }
}
