use super::*;
use gpui_kit::component::input::{Input, InputState};
use image::ImageDecoder;
use std::{fs, io::Cursor, path::PathBuf, sync::Arc};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Stored {
    names: [String; 2],
    photos: [Vec<u8>; 2],
    #[serde(default)]
    presets: [Option<usize>; 2],
}
type Photo = Option<Arc<Image>>;
#[derive(Default)]
pub(crate) struct People {
    pub names: [String; 2],
    photos: [Photo; 2],
    preview: [Photo; 2],
    presets: [Option<usize>; 2],
    choices: [Option<usize>; 2],
    fields: Vec<Entity<InputState>>,
    error: Option<&'static str>,
    pending: bool,
    revision: usize,
}

fn path() -> PathBuf {
    Library::path().with_file_name("profiles.json")
}
fn presets() -> [(&'static str, &'static str); 4] {
    [
        ("fox.svg", tr!("Лис", "Fox")),
        ("owl.svg", tr!("Сова", "Owl")),
        ("cat.svg", tr!("Кот", "Cat")),
        ("bear.svg", tr!("Медведь", "Bear")),
    ]
}
fn picture(index: usize, photo: &Photo, preset: Option<usize>) -> Img {
    if let Some((path, _)) = preset.and_then(|i| presets().get(i).copied()) {
        return img(path);
    }
    match photo {
        Some(p) => img(p.clone()),
        None => img(["white.svg", "coach.svg"][index]),
    }
}
fn thumbnail(path: PathBuf) -> anyhow::Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    anyhow::ensure!(file.metadata()?.len() <= 25 * 1024 * 1024, "size");
    let reader = image::ImageReader::new(std::io::BufReader::new(file)).with_guessed_format()?;
    use image::ImageFormat::{Jpeg, Png, WebP};
    anyhow::ensure!(matches!(reader.format(), Some(Png | Jpeg | WebP)), "format");
    let mut decoder = reader.into_decoder()?;
    let (w, h) = decoder.dimensions();
    anyhow::ensure!(
        w > 0
            && h > 0
            && u64::from(w) * u64::from(h) <= 40_000_000
            && decoder.total_bytes() <= 180_000_000,
        "dimensions"
    );
    let orientation = decoder.orientation()?;
    let mut photo = image::DynamicImage::from_decoder(decoder)?;
    photo.apply_orientation(orientation);
    let mut buffer = Cursor::new(Vec::new());
    photo
        .resize_to_fill(192, 192, image::imageops::FilterType::Triangle)
        .to_rgba8()
        .write_to(&mut buffer, Png)?;
    Ok(buffer.into_inner())
}
fn png(data: Vec<u8>) -> Photo {
    (!data.is_empty()).then(|| Arc::new(Image::from_bytes(ImageFormat::Png, data)))
}
impl People {
    pub fn load() -> Self {
        let saved: Stored = fs::read(path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let mut names = saved.names;
        for i in 0..2 {
            if names[i].is_empty() {
                names[i] = [tr!("Вы", "You"), tr!("Михаил", "Michael")][i].into();
            }
        }
        Self {
            names,
            photos: saved.photos.map(png),
            presets: saved.presets,
            ..Default::default()
        }
    }
    pub(super) fn avatar(&self, i: usize) -> Img {
        picture(i, &self.photos[i], self.presets[i])
    }
    pub(super) fn edit(&mut self, win: &mut Window, cx: &mut App) {
        self.fields = self
            .names
            .iter()
            .map(|name| cx.new(|cx| InputState::new(win, cx).default_value(name.clone())))
            .collect();
        self.preview = self.photos.clone();
        self.choices = self.presets;
        self.error = None;
        self.pending = false;
        self.revision += 1;
    }
    pub fn preset(&mut self, i: usize, choice: Option<usize>) {
        self.choices[i] = choice;
        self.preview[i] = None;
        self.error = None;
    }
    pub fn commit(&mut self, cx: &App) -> bool {
        if self.pending || self.fields.len() != 2 {
            return false;
        }
        let names: [String; 2] =
            std::array::from_fn(|i| self.fields[i].read(cx).value().trim().to_string());
        if names.iter().any(|name| {
            name.is_empty() || name.chars().count() > 24 || name.chars().any(char::is_control)
        }) {
            self.error = Some(tr!(
                "Введите оба имени длиной от 1 до 24 символов.",
                "Enter two names of 1 to 24 characters each."
            ));
            return false;
        }
        let data = Stored {
            presets: self.choices,
            names,
            photos: self
                .preview
                .each_ref()
                .map(|photo| photo.as_ref().map(|p| p.bytes.clone()).unwrap_or_default()),
        };
        let write = || -> anyhow::Result<()> {
            let target = path();
            fs::create_dir_all(target.parent().unwrap())?;
            let tmp = target.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec(&data)?)?;
            fs::rename(tmp, target)?;
            Ok(())
        };
        if write().is_err() {
            self.error = Some(tr!(
                "Не удалось сохранить профиль. Проверьте доступ к папке.",
                "Could not save your profile. Check folder permissions."
            ));
            return false;
        }
        self.photos = self.preview.clone();
        self.presets = self.choices;
        self.names = data.names;
        true
    }
}
impl Gambit {
    pub(crate) fn pick_avatar(&mut self, i: usize, cx: &mut Context<Self>) {
        if self.people.pending {
            return;
        }
        self.people.pending = true;
        self.people.error = None;
        let rev = self.people.revision;
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr!("Выбрать фото", "Choose photo").into()),
        });
        cx.spawn(async move |weak, cx| {
            let photo = match rx.await {
                Ok(Ok(Some(mut paths))) if !paths.is_empty() => {
                    let path = paths.remove(0);
                    Some(
                        cx.background_executor()
                            .spawn(async move { thumbnail(path) })
                            .await,
                    )
                }
                Ok(Ok(_)) => None,
                _ => Some(Err(anyhow::anyhow!("dialog"))),
            };
            let _ = weak.update(cx, |this, cx| {
                let p = &mut this.people;
                if p.revision != rev {
                    return;
                }
                p.pending = false;
                match photo {
                    Some(Ok(bytes)) => {
                        p.preview[i] = png(bytes);
                        p.choices[i] = None;
                    }
                    Some(Err(_)) => {
                        p.error = Some(tr!(
                            "Выберите PNG, JPG или WebP до 25 МБ и 40 Мп.",
                            "Choose a PNG, JPG or WebP up to 25 MB and 40 MP."
                        ))
                    }
                    None => {}
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(super) fn profile(&self, cx: &mut Context<Self>) -> Div {
        let p = &self.people;
        let mut form = panel(cx).size_full().p_4().gap_3().child(
            row()
                .child(label(tr!("Профиль и тренер", "Player and coach")).text_xl())
                .child(spacer())
                .child(tool(
                    "close-profile",
                    "x",
                    tr!("Закрыть", "Close"),
                    Action::Cancel,
                    cx,
                )),
        );
        for i in 0..2 {
            let mut options = row().gap_1();
            for (j, (path, title)) in presets().into_iter().enumerate() {
                options = options.child(
                    btn(("preset", 4 * i + j), "", Action::Preset(i, Some(j)), cx)
                        .ghost()
                        .size_9()
                        .p_0()
                        .tooltip(title)
                        .accessibility_label(title)
                        .when(p.choices[i] == Some(j), |b| {
                            b.border_1().border_color(cx.theme().primary)
                        })
                        .child(img(path).size_7().rounded_full())
                        .disabled(p.pending),
                );
            }
            form = form.child(
                col()
                    .gap_2()
                    .pt_3()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(
                        row()
                            .gap_3()
                            .child(
                                picture(i, &p.preview[i], p.choices[i])
                                    .size_16()
                                    .rounded_full(),
                            )
                            .child(
                                col()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        label(
                                            [
                                                tr!("Ваш ник", "Your name"),
                                                tr!("Имя тренера", "Coach name"),
                                            ][i],
                                        )
                                        .text_sm(),
                                    )
                                    .child(Input::new(&p.fields[i]).large()),
                            ),
                    )
                    .child(
                        options
                            .child(spacer())
                            .child(
                                btn(
                                    ("upload", i),
                                    tr!("Загрузить", "Upload"),
                                    Action::Upload(i),
                                    cx,
                                )
                                .h_9()
                                .disabled(p.pending),
                            )
                            .child(
                                tool(
                                    ("reset-photo", i),
                                    "rotate-ccw",
                                    tr!("Вернуть исходное фото", "Restore default photo"),
                                    Action::Preset(i, None),
                                    cx,
                                )
                                .disabled(
                                    p.pending || (p.preview[i].is_none() && p.choices[i].is_none()),
                                ),
                            ),
                    ),
            );
        }
        form.child(dim(tr!("Имя до 24 символов. Фото PNG, JPG или WebP обрезается по центру и хранится локально.", "Up to 24 characters. PNG, JPG or WebP photos are cropped to the center and saved locally."),cx).line_height(rems(1.2)))
            .child(spacer()).when(p.pending,|f|f.child(dim(tr!("Загружаю фото…", "Loading photo…"),cx)))
            .when_some(p.error,|f,e|f.child(dim(e,cx).text_color(cx.theme().danger)))
            .child(row().gap_2()
                .child(btn("cancel-profile",tr!("Отмена", "Cancel"),Action::Cancel,cx).h_11().flex_1())
                .child(btn("save-profile",tr!("Сохранить", "Save"),Action::SaveProfile,cx).primary().h_11().flex_1().disabled(p.pending)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Stored, fs, thumbnail};
    #[test]
    fn avatar_import_and_reload() {
        let path = std::env::temp_dir().join(format!("gambit-check-{}.jpg", fastrand::u64(..)));
        image::RgbImage::new(700, 300).save(&path).unwrap();
        let data = thumbnail(path.clone()).unwrap();
        fs::remove_file(path).unwrap();
        let stored = Stored {
            names: ["Игрок".into(), "Тренер".into()],
            photos: [data, vec![]],
            presets: [None, Some(1)],
        };
        let loaded: Stored = serde_json::from_slice(&serde_json::to_vec(&stored).unwrap()).unwrap();
        let img = image::load_from_memory(&loaded.photos[0]).unwrap();
        assert_eq!((img.width(), img.height()), (192, 192));
        assert_eq!(loaded.presets, [None, Some(1)]);
        assert!(thumbnail("Cargo.toml".into()).is_err());
    }
}
