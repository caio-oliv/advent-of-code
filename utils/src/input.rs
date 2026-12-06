pub type DynError = dyn core::error::Error + Send + Sync + 'static;

#[derive(Debug)]
pub struct ParseInputError {
    pub line: u32,
    pub column: u32,
    pub message: &'static str,
    pub inner: Option<Box<DynError>>,
}

impl core::fmt::Display for ParseInputError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("failed to parse input at line ")?;

        self.line.fmt(f)?;
        f.write_str(" column ")?;
        self.column.fmt(f)?;

        f.write_str(": ")?;
        f.write_str(self.message)?;

        if let Some(err) = self.inner.as_ref() {
            f.write_str("\nerror: ")?;
            err.fmt(f)?;
        }

        Ok(())
    }
}

impl core::error::Error for ParseInputError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        if let Some(err) = self.inner.as_ref() {
            return Some(err.as_ref());
        }
        None
    }
}
