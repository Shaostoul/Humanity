//! Tool pages: tasks, calendar, notes, calculator, files, websites, library, maps, Watch, music and Testing: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.tools.<field>`. The area's fields, as the design's sort names them: Tool pages: tasks, calendar, notes, calculator, files, websites, library, how-to, maps data, stuff, Watch, Testing.

#[allow(unused_imports)]
use crate::gui::*;

pub struct ToolsArea {
    pub music_dev: crate::gui::pages::dev_music::MusicDev, // the Dev page's Music card (engine/music.rs)
    pub music_page: crate::gui::pages::music::MusicPage, // the Music page: choice, tune, favourites, export, piano roll
    /// The board of the server we are on, as its `task_list` sent it (pages/tasks.rs).
    pub board_tasks: Vec<GuiTask>,
    /// Folders kept the same on all my devices (engine/synced_folders.rs, Settings > Data > Storage).
    pub synced_folders: crate::engine::synced_folders::SyncedFolders,
    pub task_search: String,
    pub task_filter_priority: Option<TaskPriority>,
    pub task_filter_assignee: String,
    pub task_show_new_form: bool,
    pub task_new_title: String,
    pub task_new_description: String,
    pub task_new_priority: TaskPriority,
    /// A board task to open on the Tasks page once the board has it (a click on a task notice,
    /// notifications rung 3): its id. The page takes it when that task is in `board_tasks`.
    pub task_open_id: Option<u32>,
    /// Your stuff (the Stuff page): what you own and where it is kept, and whose file it came from
    /// (`stuff_store`, encrypted on this device, never sent).
    pub stuff: crate::gui::stuff_store::Keep,
    /// Your earnings (the Earnings page): what you earned, paid and sold (`earnings_store`, encrypted on this device, never sent).
    pub earnings: crate::gui::earnings_store::Keep,
    /// The US agency's list of recalls, which the numbers on your things are looked up in here (pages/stuff_recalls.rs).
    pub recalls: crate::gui::pages::stuff_recalls::Recalls,
    /// The Calculator page's keypad: its sum, the answer and the past ones.
    pub calc: crate::gui::pages::calculator::sums::Pad,
    /// Which calculator the Calculator page shows (the keypad, or the pulley designer).
    pub calc_mode: crate::gui::pages::calculator::CalcMode,
    /// The Calculator page's pulley designer: its choices and last answer (docs/design/pulleys.md).
    pub pulley: crate::gui::pages::calculator::pulleys::PulleyPanel,
    pub cal_year: i32,
    pub cal_month: u32,
    pub cal_selected_day: u32,
    /// My own events, encrypted on this device per identity (`calendar_mine`, rung 3a). The form's
    /// half-typed event lives with the page (pages/calendar.rs).
    pub calendar: crate::gui::calendar_mine::Keep,
    /// How the notes' encrypted file was read and written (`notes_store`); the notes are `notes`.
    pub notes_file: crate::gui::notes_store::Keep,
    pub notes: Vec<GuiNote>,
    pub notes_selected: Option<u64>,
    pub notes_next_id: u64,
    /// The active viewer decoding a stream in the background. None when not watching.
    pub watch_viewer: Option<crate::net::live_viewer::LiveViewer>,
    /// The current decoded frame as an egui texture, re-uploaded when a new frame lands.
    pub watch_texture: Option<egui::TextureHandle>,
    /// Directory of live streams from GET /api/live: (id, title, viewers).
    /// (id, title, viewers, bound chat room) rows from GET /api/live.
    pub watch_streams: Vec<(String, String, u64, String)>,
    /// Background result channel for the directory fetch.
    pub watch_streams_rx: Option<std::sync::mpsc::Receiver<Vec<(String, String, u64, String)>>>,
    /// Last time the directory was refreshed (egui time seconds), for periodic polling.
    pub watch_last_fetch: f64,
    /// Manual "watch by name" entry on the Watch page.
    pub watch_input: String,
    /// The Files page (pages/files.rs; the Media page until 2026-10-19) and its Server Settings
    /// section, for the server on screen.
    pub files: crate::gui::pages::files::FilesState,
    /// The Apps page (pages/apps.rs): the games read, the programs found, its details and its dialogs.
    pub apps: crate::gui::pages::apps::AppsState,
    /// The How-to page (pages/how_to.rs): the how-tos once loaded, this person's runs, what is open.
    pub how_to: crate::gui::pages::how_to::HowToState,
    /// F6 location bookmarks for the Dev > Travel list (v0.913):
    /// (id, category, body label). Loaded from debug/bookmarks.json.
    pub location_bookmarks: Vec<(String, String, String)>,
    /// reuse: a request, not a kept result: true when the bookmark file changed (F6 save) and the
    /// GUI list should reload next frame.
    pub location_bookmarks_dirty: bool,
    /// Category applied to NEW F6 bookmark saves (typed in Dev > Travel).
    pub bookmark_new_category: String,
    /// Names of the map packs whose OSM geometry is drawn in the world now.
    ///
    /// Drives the in-world attribution line. ODbL treats a rendered view of
    /// OSM data as a Produced Work needing a visible notice wherever it is
    /// shown, and until v0.1226 the in-world view had the notice only in a
    /// log line and the debug console - neither of which a player sees.
    /// Empty means no OSM geometry is on screen and nothing is owed.
    pub osm_packs_drawn: Vec<String>,
    /// A file's attach step, people's `accepts_files`, kept files (pages/chat/attach_step.rs).
    pub files_flow: crate::gui::pages::chat::FilesFlow,
    /// Settings > Media: the in-app picker for the ffmpeg executable
    /// (2026-09-18). Some = the picker is open.
    pub ffmpeg_picker: Option<crate::gui::widgets::file_browser::FilePickerState>,
    /// What arrived from outside the app: a join link's question, notices' taps waiting (src/links).
    pub links: crate::links::Links,
    /// The Maps page: which view is open, its camera and selection, its own
    /// clock, its overlays and the cached sky-events scan (`gui/state_types/maps.rs`).
    /// Twenty `cosmos_*` fields until Maps increment 0 (2026-10-20).
    pub maps: MapsState,
    pub external_catalog: Vec<CatalogEntry>,
    /// In-app Library: sections of nested categories holding documents
    /// (`data/library/`). Documents only since v0.1063.
    pub library: Vec<LibrarySection>,
    /// Library tag vocabulary (`data/library/tags.json`, carried through
    /// index.json). Drives the filter chips on the Library page.
    pub library_tags: Vec<LibraryTagGroup>,
    /// The document the Library opens on when nothing asked for one (catalog.json `default`).
    pub library_default: Option<String>,
    /// The plain words the Library's and the How-to page's searches read
    /// (data/front_door/search_words.json), loaded with the Library.
    pub plain_words: humanity_core::plain_words::PlainWords,
    /// Library rail order: false = A to Z (the default), true = the catalog's
    /// suggested reading order. Kept as `AppConfig::library_suggested_order`.
    pub library_suggested_order: bool,
    /// The syllabus (`data/curriculum/syllabus.json`): every subject a person
    /// needs, with the state of each topic's four layers. The Library renders
    /// it as a third view beside Documents and Dictionary.
    pub curriculum: CurriculumData,
    /// QA test tasks (`data/testing/qa_tasks.json`) shown on the Testing page.
    pub qa_test_tasks: Vec<QaTestTask>,
    /// Per-task local status: id → "passed" / "issue" / "" (untouched).
    pub qa_test_status: std::collections::HashMap<String, String>,
    /// Per-task draft note (when typing into Report Issue field).
    pub qa_test_note: std::collections::HashMap<String, String>,
    /// Filter chip on the Testing page: "all" / category id.
    pub qa_test_filter: String,
    /// The websites database (`data/web/sites.json`): categories + one record
    /// per site with its embedding-legality and affiliate fields. Shown on the
    /// Websites page; the web mirror (web/pages/websites.html) reads the same file.
    pub web_sites: WebSites,
    /// Filter chip on the Websites page: "all" / category id.
    pub websites_filter: String,
    /// The readable web view (widgets/web_view.rs): history, the in-flight
    /// fetch and the page on screen. Only used when `settings.readable_web`.
    pub web_view: widgets::web_view::WebViewState,
}

impl Default for ToolsArea {
    fn default() -> Self {
        let (cal_year, cal_month, cal_selected_day) = crate::gui::pages::calendar::today();
        Self {
            music_dev: Default::default(),
            music_page: Default::default(),
            board_tasks: Vec::new(),
            synced_folders: Default::default(),
            task_search: String::new(),
            task_filter_priority: None,
            task_filter_assignee: String::new(),
            task_show_new_form: false,
            task_new_title: String::new(),
            task_new_description: String::new(),
            task_new_priority: TaskPriority::Medium,
            task_open_id: None,
            stuff: Default::default(),
            earnings: Default::default(),
            recalls: Default::default(),
            calc: Default::default(),
            calc_mode: Default::default(),
            pulley: Default::default(),
            cal_year,
            cal_month,
            cal_selected_day,
            calendar: Default::default(),
            notes_file: Default::default(),
            notes: Vec::new(),
            notes_selected: None,
            notes_next_id: 1,
            watch_viewer: None,
            watch_texture: None,
            watch_streams: Vec::new(),
            watch_streams_rx: None,
            watch_last_fetch: 0.0,
            watch_input: String::new(),
            files: Default::default(),
            apps: Default::default(),
            how_to: Default::default(),
            location_bookmarks: Vec::new(),
            location_bookmarks_dirty: true,
            bookmark_new_category: String::new(),
            osm_packs_drawn: Vec::new(),
            files_flow: Default::default(),
            ffmpeg_picker: None,
            links: Default::default(),
            maps: MapsState::default(),
            external_catalog: Vec::new(),
            library: Vec::new(),
            library_tags: Vec::new(),
            library_default: None,
            plain_words: Default::default(),
            library_suggested_order: false,
            curriculum: CurriculumData { subjects: Vec::new(), topics: Vec::new() },
            qa_test_tasks: Vec::new(),
            qa_test_status: std::collections::HashMap::new(),
            qa_test_note: std::collections::HashMap::new(),
            qa_test_filter: "all".to_string(),
            web_sites: WebSites::default(),
            websites_filter: "all".to_string(),
            web_view: widgets::web_view::WebViewState::new(),
        }
    }
}
