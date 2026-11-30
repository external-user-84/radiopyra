//! A Slint model over search results that loads rows lazily, page by page,
//! from `fresh.pyra`. The list view only asks for visible rows, so showing
//! all ~52 000 stations costs a few pages of memory, not the whole table.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use radiopyra_stations::db::{SearchQuery, StationDb};
use radiopyra_stations::model::Station;
use slint::{Model, ModelTracker, SharedString};

use crate::StationRow;

const PAGE: usize = 200;
const MAX_CACHED_PAGES: usize = 40;

pub struct StationsModel {
    db: Rc<StationDb>,
    query: SearchQuery,
    count: usize,
    pages: RefCell<HashMap<usize, Rc<Vec<Station>>>>,
}

impl StationsModel {
    pub fn new(db: Rc<StationDb>, text: &str) -> Self {
        let query = SearchQuery {
            text: text.to_string(),
            ..Default::default()
        };
        let count = db.count(&query).map(|c| c.max(0) as usize).unwrap_or(0);
        Self {
            db,
            query,
            count,
            pages: RefCell::new(HashMap::new()),
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    fn page(&self, page: usize) -> Option<Rc<Vec<Station>>> {
        if let Some(p) = self.pages.borrow().get(&page) {
            return Some(p.clone());
        }
        let q = SearchQuery {
            limit: PAGE,
            offset: page * PAGE,
            ..self.query.clone()
        };
        let rows = Rc::new(self.db.search(&q).ok()?);
        let mut pages = self.pages.borrow_mut();
        if pages.len() >= MAX_CACHED_PAGES {
            pages.clear();
        }
        pages.insert(page, rows.clone());
        Some(rows)
    }

    pub fn station(&self, row: usize) -> Option<Station> {
        if row >= self.count {
            return None;
        }
        self.page(row / PAGE)?.get(row % PAGE).cloned()
    }
}

fn to_row(s: &Station) -> StationRow {
    StationRow {
        name: SharedString::from(s.name.as_str()),
        country: SharedString::from(short_country(&s.country, &s.countrycode)),
        tags: SharedString::from(s.tags.replace(',', ", ")),
        language: SharedString::from(s.language.replace(',', ", ")),
        has_alt: s.url_alt.is_some(),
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
        let page = self.page(row / PAGE)?;
        page.get(row % PAGE).map(to_row)
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        // Results never change in place; a new search creates a new model.
        &()
    }
}
