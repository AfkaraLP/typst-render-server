use tiny_skia::Pixmap;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::layout::PagedDocument;
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

const HEADER: &str = "#set page(width: auto, height: auto, margin: 4pt)";

#[derive(Debug, Copy, Clone)]
pub enum Error {
    TypstCompile,
    NoPage,
}
pub type Result<T> = core::result::Result<T, Error>;

pub struct TypstWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
}
impl TypstWorld {
    #[inline]
    pub fn init() -> Self {
        let fonts: Vec<Font> = typst_assets::fonts()
            .flat_map(|b| Font::iter(Bytes::new(b)))
            .collect();
        let book = LazyHash::new(FontBook::from_fonts(&fonts));
        let library = LazyHash::new(Library::default());
        Self {
            library,
            book,
            fonts,
            main: Source::detached(""),
        }
    }
    #[inline]
    pub fn render_typst(&mut self, source: &str, pixel_per_pt: f32) -> Result<Pixmap> {
        self.main = Source::detached(format!(
            "{HEADER}
{source}"
        ));

        let doc = typst::compile::<PagedDocument>(self)
            .output
            .map_err(|_| Error::TypstCompile)?;
        let page = doc.pages.first().ok_or(Error::NoPage)?;
        Ok(typst_render::render(page, pixel_per_pt))
    }
}
impl World for TypstWorld {
    #[inline]
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    #[inline]
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    #[inline]
    fn main(&self) -> FileId {
        self.main.id()
    }
    #[inline]
    fn source(&self, id: FileId) -> FileResult<Source> {
        (id == self.main.id())
            .then(|| self.main.clone())
            .ok_or_else(|| FileError::NotFound(id.vpath().as_rootless_path().into()))
    }
    #[inline]
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        Err(FileError::NotFound(id.vpath().as_rootless_path().into()))
    }
    #[inline]
    fn font(&self, i: usize) -> Option<Font> {
        self.fonts.get(i).cloned()
    }
    #[inline]
    fn today(&self, _: Option<i64>) -> Option<Datetime> {
        None
    }
}
