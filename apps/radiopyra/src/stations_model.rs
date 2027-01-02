//! A Slint model over search results that loads rows lazily, page by page,
//! from `fresh.pyra`. The list view only asks for visible rows, so showing
//! all ~65 000 stations costs a few pages of memory, not the whole table.
//! The search itself (the ordered ids of all matches) runs on a search
//! thread (`search.rs`); a page is then a quick lookup by id, however far
//! down the list.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use radiopyra_stations::db::{Sort, StationDb};
use radiopyra_stations::model::Station;
use slint::{Model, ModelNotify, ModelTracker, SharedString};

use crate::StationRow;

const PAGE: usize = 200;
const MAX_CACHED_PAGES: usize = 40;

pub struct StationsModel {
    /// `None` once [`detach`](Self::detach)ed.
    db: RefCell<Option<Rc<StationDb>>>,
    /// Database ids of the matches, in display order.
    ids: Vec<i64>,
    count: usize,
    pages: RefCell<HashMap<usize, Rc<Vec<Station>>>>,
    /// URLs of favourite stations (shared with the app, updated in place).
    favs: Rc<RefCell<HashSet<String>>>,
    /// URLs of those not in the station database.
    gone: Rc<RefCell<HashSet<String>>>,
    notify: ModelNotify,
    /// Stations shown before the database results (matching the search):
    /// the user's own stations, or the favourites with "only favourites".
    own: Vec<Station>,
    /// `own` are the user's own stations (editable, can be deleted).
    own_are_mine: bool,
}

impl StationsModel {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: Rc<StationDb>,
        text: &str,
        ids: Vec<i64>,
        favs: Rc<RefCell<HashSet<String>>>,
        gone: Rc<RefCell<HashSet<String>>>,
        own_all: &[Station],
        own_are_mine: bool,
        (sort, descending): (Sort, bool),
    ) -> Self {
        let words: Vec<String> = text.split_whitespace().map(|w| w.to_lowercase()).collect();
        let own: Vec<Station> = own_all
            .iter()
            .filter(|s| {
                let hay =
                    format!("{} {} {} {}", s.name, s.tags, s.country, s.language).to_lowercase();
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .cloned()
            .collect();
        let mut own = own;
        let key = |s: &Station| -> String {
            match sort {
                Sort::Relevance => String::new(),
                Sort::Name => s.name.to_lowercase(),
                Sort::Country => s.country.to_lowercase(),
                Sort::Tags => s.tags.to_lowercase(),
                Sort::Language => s.language.to_lowercase(),
            }
        };
        if sort != Sort::Relevance {
            own.sort_by_key(|s| key(s));
            if descending {
                own.reverse();
            }
        }
        let count = ids.len() + own.len();
        Self {
            db: RefCell::new(Some(db)),
            ids,
            count,
            pages: RefCell::new(HashMap::new()),
            favs,
            gone,
            notify: ModelNotify::default(),
            own,
            own_are_mine,
        }
    }

    /// Re-read visible rows (e.g. after favourites changed) without
    /// resetting the scroll position.
    pub fn refresh(&self) {
        for row in 0..self.count.min(100_000) {
            if row < self.own.len()
                || self
                    .pages
                    .borrow()
                    .contains_key(&((row - self.own.len()) / PAGE))
            {
                self.notify.row_changed(row);
            }
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    fn page(&self, page: usize) -> Option<Rc<Vec<Station>>> {
        if let Some(p) = self.pages.borrow().get(&page) {
            return Some(p.clone());
        }
        let start = (page * PAGE).min(self.ids.len());
        let end = (start + PAGE).min(self.ids.len());
        let db = self.db.borrow().clone()?;
        let rows = Rc::new(db.by_ids(&self.ids[start..end]).ok()?);
        let mut pages = self.pages.borrow_mut();
        if pages.len() >= MAX_CACHED_PAGES {
            pages.clear();
        }
        pages.insert(page, rows.clone());
        Some(rows)
    }

    /// Let go of the database file, so that it can be replaced. What was on
    /// the screen stays there until the next list takes its place.
    pub fn detach(&self) {
        *self.db.borrow_mut() = None;
    }

    /// The row that shows `station`, which may come from an older database.
    pub fn row_of(&self, station: &Station) -> Option<usize> {
        if let Some(i) = self.own.iter().position(|s| s.url == station.url) {
            return Some(i);
        }
        let db = self.db.borrow().clone()?;
        let id = db.by_uuid(&station.uuid).ok()??.id;
        let i = self.ids.iter().position(|x| *x == id)?;
        Some(self.own.len() + i)
    }

    pub fn station(&self, row: usize) -> Option<Station> {
        if row >= self.count {
            return None;
        }
        if row < self.own.len() {
            return Some(self.own[row].clone());
        }
        let r = row - self.own.len();
        self.page(r / PAGE)?.get(r % PAGE).cloned()
    }
}

fn to_row(s: &Station, fav: bool, own: bool) -> StationRow {
    StationRow {
        name: SharedString::from(s.name.as_str()),
        country: SharedString::from(short_country(&s.country, &s.countrycode)),
        tags: SharedString::from(s.tags.replace(',', ", ")),
        language: SharedString::from(s.language.replace(',', ", ")),
        has_alt: s.url_alt.is_some(),
        fav,
        own,
        gone: false,
    }
}

/// Radio-Browser uses official long names ("The United States Of America");
/// keep the narrow column readable.
fn short_country(name: &str, code: &str) -> String {
    match code {
        "US" => "USA".into(),
        "GB" => "United Kingdom".into(),
        "RU" => "Russia".into(),
        "KR" => "South Korea".into(),
        "KP" => "North Korea".into(),
        "IR" => "Iran".into(),
        "SY" => "Syria".into(),
        "TW" => "Taiwan".into(),
        "VE" => "Venezuela".into(),
        "BO" => "Bolivia".into(),
        "TZ" => "Tanzania".into(),
        "MD" => "Moldova".into(),
        "CZ" => "Czechia".into(),
        "NL" => "Netherlands".into(),
        "PH" => "Philippines".into(),
        "AE" => "UAE".into(),
        "DO" => "Dominican Rep.".into(),
        _ => name.strip_prefix("The ").unwrap_or(name).to_string(),
    }
}

impl Model for StationsModel {
    type Data = StationRow;

    fn row_count(&self) -> usize {
        self.count
    }

    fn row_data(&self, row: usize) -> Option<StationRow> {
        if row >= self.count {
            return None;
        }
        let favs = self.favs.borrow();
        if row < self.own.len() {
            let s = &self.own[row];
            return Some(StationRow {
                gone: self.gone.borrow().contains(&s.url),
                ..to_row(s, favs.contains(&s.url), self.own_are_mine)
            });
        }
        let r = row - self.own.len();
        let page = self.page(r / PAGE)?;
        page.get(r % PAGE)
            .map(|s| to_row(s, favs.contains(&s.url), false))
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }
}
