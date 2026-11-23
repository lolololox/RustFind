use eframe::egui::{self};
use ignore::WalkBuilder;
use std::sync::{Arc, Mutex};
use std::{thread};
use std::sync::mpsc::{self, Receiver, Sender};
use egui::{Color32};
use egui_extras::{TableBuilder, Column};
use std::time::Instant;
use std::fs;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "RustFind",
        options,
        Box::new(|_cc| Ok(Box::new(RustFind::new()))),
    )
}

#[derive(Debug, Clone)]
pub struct FileData {
    pub name: String,
    pub path: String,
    pub size: f64,
    pub is_dir: bool,
}

struct RustFind {
    search_query: String,
    results: Vec<FileData>,
    search_rx: Option<mpsc::Receiver<Vec<FileData>>>,
    index_data: Vec<FileData>,
    index_rx: Option<Receiver<Vec<FileData>>>,
    indexed: bool,
    has_searched: bool,
    indexing_time: u32,
    indexing_start: Option<Instant>
}

impl RustFind {
    fn new() -> Self {
        let mut app = Self {
            search_query: String::new(),
            results: Vec::new(),
            search_rx: None,
            index_data: Vec::new(),
            index_rx: None,
            indexed: false,
            has_searched: false,
            indexing_time: 0,
            indexing_start: None,
        };

        app.start_indexing();
        app
    }

    fn search(search_query: String, tx: Sender<Vec<FileData>>) {
        let result_vec = Arc::new(Mutex::new(Vec::new()));
        // let result_clone = Arc::clone(&result_vec);

        let disks = RustFind::get_all_disks();

        for disk in disks {
            let query = search_query.clone();
            let result_clone = Arc::clone(&result_vec);

            let walker = WalkBuilder::new(disk)
                .hidden(false)
                .git_ignore(false)
                .git_global(false)
                .git_exclude(false)
                .threads(4)
                .build_parallel();

            walker.run(move || {
                let results = Arc::clone(&result_clone);
                let low_query = query.to_lowercase();

                Box::new(move |result| {
                    if let Ok(entry) = result {
                        let parse_low_query = RustFind::parse_request(&low_query);

                        if entry.file_type().is_some_and(|ft| ft.is_file() || ft.is_dir()) {
                            let file_name = entry.file_name().to_string_lossy();
                            // let normalized_path = path.replace('/', "\\").to_lowercase();

                            let name = file_name.into_owned();
                            let path = entry.path().display().to_string();
                            let Ok(metadata) = entry.metadata() else {
                                return ignore::WalkState::Continue;
                            };
                            let mb_size = metadata.len() as f64 / 1024.0 / 1024.0;
                            let is_dir = metadata.is_dir();

                            let file_data = FileData {
                                name,
                                path,
                                size: mb_size,
                                is_dir: is_dir,
                            };

                            if RustFind::matches_query(&file_data, &parse_low_query) {
                                results.lock().unwrap().push(file_data);

                            }
                        }
                    }
                    ignore::WalkState::Continue
                })
            });
        }

        let mut guard = result_vec.lock().unwrap();
        let results = std::mem::take(&mut *guard);
        let _ = tx.send(results);
    }

    fn start_indexing(&mut self) {
        let (tx, rx) = mpsc::channel();

        self.index_data.clear();
        self.results.clear();
        self.has_searched = false;

        self.indexed = false;
        self.indexing_time = 0;
        self.indexing_start = Some(Instant::now());

        self.search_rx = None;
        self.index_rx = Some(rx);

        thread::spawn(move || {
            let res = RustFind::indexing_files();
            let _ = tx.send(res);
        });
    }

    fn indexing_files() -> Vec<FileData> {
        let (tx, rx): (Sender<Vec<FileData>>, Receiver<Vec<FileData>>) = mpsc::channel();

        thread::spawn(move || {
            RustFind::search(String::new(), tx);
        });

        rx.recv().unwrap()
    }

    fn search_index(&self, query: String) -> Vec<FileData> {
        let query = query.to_lowercase();
        let groups = Self::parse_request(&query);

        self.index_data
            .iter()
            .filter(|file| Self::matches_query(file, &groups))
            .cloned()
            .collect()
    }

    fn get_all_disks() -> Vec<String> {
        (b'A'..=b'Z')
            .map(|letter| format!("{}:\\", letter as char))
            .filter(|drive| fs::read_dir(drive).is_ok())
            .collect()
    }

    fn parse_request(query: &String) -> Vec<Vec<&str>> {
        query
            .split('|')
            .map(|group| {
                group
                    .split('&')
                    .map(str::trim)
                    .collect()
            })
            .collect()
    }

    fn matches_query(file: &FileData, groups: &[Vec<&str>]) -> bool {
        if groups == [[""]] {
            return true
        }

        let name = file.name.to_lowercase();
        let path = file.path.to_lowercase();

        groups.iter().any(|group| {
            !group.is_empty() && group.iter().all(|term| {
                !term.is_empty() && (
                    name.contains(term) || path.contains(term)
                )
            })
        })
    }
}

#[cfg(test)]
mod test {
    use crate::{FileData, RustFind};

    #[test]
    fn qwe() {
        let query = String::from("Hello & world");
        let res = RustFind::parse_request(&query);
        println!("{:#?}", res);
        assert_eq!(res, [["Hello", "world"]]);

        let query = String::from("Hello | world");
        let res = RustFind::parse_request(&query);
        println!("{:#?}", res);
        assert_eq!(res, [["Hello"], ["world"]]);

        let query = String::from("cat & dog | bird & fish");
        let res = RustFind::parse_request(&query);
        println!("{:#?}", res);
        assert_eq!(res, [["cat", "dog"], ["bird", "fish"]]);
    }

    #[test]
    fn asd() {
        let strus = FileData {
            name: String::from("hello.exe"),
            path: String::from(r"C:\world\hello.exe"),
            size: 64.0,
            is_dir: false,
        };
        let query = String::from("asdasd & world | hello");
        let query_vec = RustFind::parse_request(&query);
        let res = RustFind::matches_query(&strus, &query_vec);
        assert_eq!(res, true);

        let query = String::from("hello & world | asdasd");
        let query_vec = RustFind::parse_request(&query);
        let res = RustFind::matches_query(&strus, &query_vec);
        assert_eq!(res, true);

        let query = String::from("asdasd & world");
        let query_vec = RustFind::parse_request(&query);
        let res = RustFind::matches_query(&strus, &query_vec);
        assert_eq!(res, false);
    }

    #[test]
    fn zxc() {
        let file = FileData {
            name: String::from("hook-datasets.cpython-313.pyc"),
            path: String::from(
                r"C:\Users\n1475\AppData\Roaming\Python\Python313\site-packages\_pyinstaller_hooks_contrib\stdhooks\__pycache__\hook-datasets.cpython-313.pyc"
            ),
            size: 0.0,
            is_dir: false,
        };

        let query = String::from("hook & datasets");
        let parsed = RustFind::parse_request(&query);

        assert!(RustFind::matches_query(&file, &parsed));

    }
}

impl eframe::App for RustFind {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        let button_size = egui::vec2(120.0, 40.0);
        // let center_exit_btn_rect = egui::Rect::from_center_size(ui.max_rect().right_top() + egui::vec2(-70.0, 30.0), button_size);
        // let left_top_exit_btn_rect = egui::Rect::from_center_size(ui.max_rect().left_top() + egui::vec2(70.0, 30.0), button_size);
        // let center_top_line_nt_rect = egui::Rect::from_center_size(ui.max_rect().center_top(), egui::vec2(60.0, 22.0));
        let center_line_nt_rect = egui::Rect::from_center_size(ui.max_rect().center(), button_size);


        if ui.input(|i| i.key_pressed(egui::Key::F11)) {
            let current_fullscreen = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ui.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!current_fullscreen));
        }

        ui.horizontal(|ui| {
            if ui.add_sized(button_size, egui::Button::new("Очистить")).clicked() {
                self.results.clear();
                self.has_searched = false;
            }

            ui.with_layout (
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let text = format!("Индексирование завершено! {} сек", self.indexing_time);
                    if self.indexed {
                        ui.label(text);
                        if ui.add_sized(button_size, egui::Button::new("Переиндексация")).clicked() {
                            self.start_indexing();
                        }
                    } else {
                        ui.label("Идёт индексация!");
                    }

            });

            ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {

                        if ui.add_sized(button_size, egui::Button::new("Выйти")).clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
            })
        });

        ui.add_sized((ui.available_width(), 20.0), egui::TextEdit::singleline(&mut self.search_query));

        if ui.add_sized((ui.available_width(), 40.0), egui::Button::new("Найти")).clicked() {
            if self.search_query.is_empty() {
                // println!("Поиск пуст!");
            } else {
                let search_query = self.search_query.clone();

                if self.indexed {
                    let results = self.search_index(search_query);
                    self.results = results;
                    self.has_searched = true;
                }
                else {
                    let (tx, rx): (Sender<Vec<FileData>>, Receiver<Vec<FileData>>) = mpsc::channel();

                    thread::spawn(move || {RustFind::search(search_query, tx);});

                    self.search_rx = Some(rx);
                }
            }
        }

        egui::ScrollArea::vertical()
            .max_height(ui.ctx().content_rect().height())
            .max_width(ui.available_width())
            .show(ui, |ui| {
                let count_of_res = self.results.len();
                if count_of_res != 0 {
                    ui.label(format!("Кол-во результатов: {count_of_res}"));
                }
                let row_height =
                    ui.text_style_height(&egui::TextStyle::Body)
                    + ui.spacing().item_spacing.y;

                TableBuilder::new(ui)
                    .striped(true)
                    .column(Column::exact(45.0))
                    .column(Column::remainder())
                    .column(Column::remainder())
                    .column(Column::exact(100.0))
                    .header(24.0, |mut header| {
                        header.col(|ui| { ui.label("№"); });
                        header.col(|ui| { ui.label("Название"); });
                        header.col(|ui| { ui.label("Путь"); });
                        header.col(|ui| { ui.label("Размер"); });
                    })
                    .body(|body| {
                        body.rows(row_height, self.results.len(), |mut row| {
                            let index = row.index();
                            let result = &self.results[index];

                            row.col(|ui| {
                                ui.colored_label(Color32::PURPLE, (index + 1).to_string());
                            });

                            row.col(|ui| {
                                ui.colored_label(Color32::GREEN, &result.name);
                            });

                            row.col(|ui| {
                                ui.colored_label(Color32::GOLD, &result.path);
                            });

                            if result.is_dir {
                                row.col(|ui| {
                                        ui.colored_label(Color32::LIGHT_BLUE, "Н/Д");
                                    });
                            }
                            else {
                                row.col(|ui| {
                                    let size = if result.size <= 0.001 {
                                        "~0 MB".to_string()
                                    } else {
                                        format!("{:.2} MB", result.size)
                                    };

                                    ui.colored_label(Color32::LIGHT_BLUE, size);
                                });
                            }
                        });
                    });

                if self.has_searched && self.results.is_empty() {
                    ui.put(
                        center_line_nt_rect,
                        egui::Label::new("Ничего не найдено!"),
                    );
                }
            });

        if let Some(rx) = &self.search_rx {
            if let Ok(results) = rx.try_recv() {
                self.results = results;
                self.search_rx = None;
                self.has_searched = true;
            }
        }

        let received = self.index_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());

        if let Some(res) = received {
            self.index_data = res;
            self.index_rx = None;
            self.indexed = true;
            let start = self.indexing_start;
            if let Some(_) = start {
                self.indexing_time = start.unwrap().elapsed().as_secs() as u32;
            }

        }

    }
}
