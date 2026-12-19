// SPDX-License-Identifier: GPL-3.0-or-later
//! The Detect family's editors: Detect image, Detect
//! text and Detect pixel, with their match tests' result lines.

use super::answer::hex_to_rgb;
use super::shell::{card, hint, indented, row};
use super::widgets::{dec, int, pick_button, search_area};
use super::{Ed, MatchResult, ScreenRequest};
use crate::ui::icons::{self, Icon};
use crate::ui::kit::{self, Button, Skin};
use egui::{Color32, Sense, Stroke, StrokeKind, Ui, vec2};
use macronaut_core::script::{Kind, ThenClick};

const TIMEOUT_TIP: &str =
    "Por quanto tempo procurar antes que a etapa desista e siga pela saída de erro.";

/// What a result line looks like: an optional mark, its text, its colour.
pub fn result_line(sk: Skin, r: &MatchResult) -> (Option<Icon>, String, Color32) {
    let (green, amber, red, muted) = (sk.c("green"), sk.c("amber"), sk.c("red"), sk.c("muted"));
    match r {
        MatchResult::NoImage => (None, "Primeiro selecione ou capture uma imagem.".into(), muted),
        MatchResult::Unreadable => (None, "Não foi possível ler a imagem de referência.".into(), red),
        MatchResult::Failed(m) => (None, format!("O teste falhou: {m}"), red),
        MatchResult::Image { pct, need } if pct >= need => (
            Some(icons::check),
            format!("Match {pct}%   (≥ {need}% needed)"),
            green,
        ),
        MatchResult::Image { pct, need } => (
            Some(icons::cross),
            format!("Best {pct}%   (below {need}% — lower confidence or recapture)"),
            amber,
        ),
        MatchResult::NoText => (None, "Primeiro informe o texto a ser localizado.".into(), muted),
        MatchResult::NoOcr(m) => (Some(icons::warning), m.clone(), amber),
        MatchResult::Text {
            summary,
            matched,
            score,
            need,
            strong,
        } => {
            if !matched {
                if summary.trim().is_empty() {
                    (Some(icons::cross), "Nenhum resultado.".into(), amber)
                } else {
                    (None, summary.clone(), amber)
                }
            } else if score < need {
                (
                    None,
                    format!(
                        "{summary}\n(below your {}% confidence setting — would NOT trigger; lower it to use this match)",
                        (need * 100.0).round()
                    ),
                    amber,
                )
            } else if *strong {
                (None, summary.clone(), green)
            } else {
                (None, summary.clone(), kit::mix(green, amber, 0.35))
            }
        }
    }
}

/// Draws a match test's result: a mark and text in the outcome's colour.
/// Text results scroll and can be selected, as 2.3.7's did.
pub fn result(ui: &mut Ui, sk: Skin, r: &MatchResult) {
    let (icon, text, colour) = result_line(sk, r);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = sk.n("gap_s");
        if let Some(icon) = icon {
            let (rect, _) =
                ui.allocate_exact_size(vec2(sk.n("icon"), sk.n("icon")), Sense::hover());
            icon(ui.painter(), rect, colour);
        }
        let label = egui::RichText::new(text)
            .font(sk.font(sk.n("font_body")))
            .color(colour);
        if matches!(r, MatchResult::Text { .. }) {
            egui::ScrollArea::vertical()
                .id_salt("match-result")
                .max_height(sk.n("editors_result_h"))
                .show(ui, |ui| ui.add(egui::Label::new(label).selectable(true)));
        } else {
            ui.label(label);
        }
    });
}

/// The test button: raises a [`ScreenRequest::TestMatch`].
fn test_button(ui: &mut Ui, ed: &mut Ed, text: &str, tip: &str) {
    let req = ScreenRequest::TestMatch {
        node: ed.id.to_string(),
    };
    let label = if ed.waiting(&req) { "Testing…" } else { text };
    let r = Button::new(label)
        .icon(icons::lens)
        .enabled(!ed.busy())
        .tooltip(tip)
        .show(ui, ed.sk);
    if r.clicked() {
        ed.st.result = None;
        ed.ask = Some(req);
    }
}

/// The image path with Browse… and Capture….
pub fn image_row(ui: &mut Ui, ed: &mut Ed, path: &mut String) {
    let sk = ed.sk;
    row(ui, sk, "Image", |ui| {
        let w = ui.available_width() - 2.0 * sk.n("editors_num_w") - 2.0 * sk.n("gap_s");
        if kit::text_field(ui, sk, path, w, "Caminho para PNG/JPEG…").changed() {
            ed.st.result = None;
        }
        let id = ed.id.to_string();
        let browse = Button::new("Procurar…")
            .enabled(!ed.busy())
            .width(sk.n("editors_num_w"))
            .show(ui, sk);
        if browse.clicked() {
            ed.ask = Some(ScreenRequest::BrowseImage { node: id.clone() });
        }
        let cap = ScreenRequest::CaptureImage { node: id };
        let text = if ed.waiting(&cap) {
            "Capturing…"
        } else {
            "Capture…"
        };
        let r = Button::new(text)
            .icon(icons::region)
            .enabled(!ed.busy())
            .width(sk.n("editors_num_w"))
            .tooltip("Desenhe um retângulo na tela para usar esse recorte como imagem")
            .show(ui, sk);
        if r.clicked() {
            ed.ask = Some(cap);
        }
    });
}

/// "Desistir após", in whole seconds; 0 waits for ever.
fn give_up(ui: &mut Ui, sk: Skin, timeout_s: &mut f64) {
    row(ui, sk, "Desistir após", |ui| {
        dec(
            ui,
            sk,
            timeout_s,
            (0.0, 3600.0, 1.0, 0),
            sk.n("editors_dur_w"),
            " s",
            Some("∞ (sem limite de tempo)"),
            TIMEOUT_TIP,
        );
    });
}

/// The button and double-click row of "Quando encontrado".
fn click_row(ui: &mut Ui, sk: Skin, then: &mut ThenClick) {
    row(ui, sk, "Button", |ui| {
        let names: Vec<String> = ["Left", "Right", "Middle", "Voltar", "Forward"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut i = super::pointer::button_index(then.button);
        if kit::dropdown(
            ui,
            sk,
            "detect-button",
            &mut i,
            &names,
            sk.n("editors_dur_w"),
        )
        .changed()
        {
            then.button = super::pointer::button_at(i);
        }
        let mut double = then.clicks == 2;
        if kit::checkbox(ui, sk, &mut double, "Double-click", true).changed() {
            then.clicks = if double { 2 } else { 1 };
        }
    });
}

/// The form of a Detect image, text or pixel step.
pub fn form(ui: &mut Ui, ed: &mut Ed, kind: &mut Kind) {
    let sk = ed.sk;
    let small = sk.n("editors_small_w");
    match kind {
        Kind::DetectImage(d) => {
            card(
                ui,
                sk,
                "O que procurar",
                Some(
                    "A small, distinctive crop matches far better than a large one with a changing background.",
                ),
                |ui| {
                    image_row(ui, ed, &mut d.target.image_path);
                    row(ui, sk, "Área de busca", |ui| {
                        search_area(ui, ed, &mut d.target.region)
                    });
                    row(ui, sk, "Precisão da correspondência", |ui| {
                        if dec(
                            ui,
                            sk,
                            &mut d.target.confidence,
                            (0.1, 1.0, 0.05, 2),
                            small,
                            "",
                            None,
                            "O nível de precisão exigido. Reduza-o se o script deixar de reconhecer a imagem em outra tela.",
                        ) {
                            ed.st.result = None;
                        }
                        test_button(
                            ui,
                            ed,
                            "Testar correspondência",
                            "Capturar a tela agora e verificar a correspondência desta imagem",
                        );
                    });
                    if let Some(r) = ed.st.result.clone() {
                        indented(ui, sk, |ui| result(ui, sk, &r));
                    }
                    if !d.target.image_path.trim().is_empty() {
                        let caption = if d.then.click {
                            "Destino do clique — clique na imagem para definir onde clicar:"
                        } else {
                            "Região capturada:"
                        };
                        indented(ui, sk, |ui| hint(ui, sk, caption));
                        indented(ui, sk, |ui| {
                            super::preview::click_point(
                                ui,
                                sk,
                                &mut ed.st.preview,
                                d.target.image_path.trim(),
                                (&mut d.then.offset_x, &mut d.then.offset_y),
                            );
                        });
                    }
                },
            );
            card(ui, sk, "Por quanto tempo esperar", None, |ui| {
                give_up(ui, sk, &mut d.target.timeout_s)
            });
            card(
                ui,
                sk,
                "Quando encontrado",
                Some(
                    "Opcionalmente, clique no elemento que estava aguardando, em vez de apenas continuar.",
                ),
                |ui| {
                    indented(ui, sk, |ui| {
                        kit::checkbox(
                            ui,
                            sk,
                            &mut d.then.click,
                            "Click the image when it appears",
                            true,
                        );
                    });
                    if d.then.click {
                        click_row(ui, sk, &mut d.then);
                    }
                },
            );
        }
        Kind::DetectText(d) => {
            card(
                ui,
                sk,
                "O que procurar",
                Some(
                    "A region is both faster and more accurate than the whole desktop — OCR downscales small text.",
                ),
                |ui| {
                    row(ui, sk, "Text", |ui| {
                        let w = ui.available_width();
                        if kit::text_field(ui, sk, &mut d.target.text, w, "ex.: Carregamento concluído")
                            .changed()
                        {
                            ed.st.result = None;
                        }
                    });
                    row(ui, sk, "Área de busca", |ui| {
                        search_area(ui, ed, &mut d.target.region)
                    });
                    row(ui, sk, "Matching", |ui| {
                        kit::checkbox(ui, sk, &mut d.target.case_sensitive, "Case-sensitive", true);
                        let r = kit::checkbox(
                            ui,
                            sk,
                            &mut d.target.fuzzy,
                            "Tolerate minor OCR misreads",
                            true,
                        );
                        kit::tip(
                            r,
                            "Match even when OCR reads a few characters wrong. Uncheck for strict exact matching.",
                        );
                        let r = kit::checkbox(
                            ui,
                            sk,
                            &mut d.target.active_window,
                            "Somente na janela em primeiro plano",
                            true,
                        );
                        kit::tip(
                            r,
                            "Ignore the same words in other windows and on other monitors. Replaces the search area.",
                        );
                    });
                    if d.target.active_window {
                        row(ui, sk, "Título da janela", |ui| {
                            let w = ui.available_width();
                            let r = kit::text_field(
                                ui,
                                sk,
                                &mut d.target.window_title,
                                w,
                                "opcional, ex.: usuário/repositório",
                            );
                            kit::tip(
                                r,
                                "Read only while the window in front's title holds this name, and click only into that window.",
                            );
                        });
                    }
                    row(ui, sk, "Min. confidence", |ui| {
                        dec(
                            ui,
                            sk,
                            &mut d.target.min_score,
                            (0.1, 1.0, 0.05, 2),
                            small,
                            "",
                            None,
                            "",
                        );
                        test_button(
                            ui,
                            ed,
                            "Test text",
                            "Read the screen now and report what text recognition finds",
                        );
                    });
                    if let Some(r) = ed.st.result.clone() {
                        indented(ui, sk, |ui| result(ui, sk, &r));
                    }
                },
            );
            card(ui, sk, "Por quanto tempo esperar", None, |ui| {
                give_up(ui, sk, &mut d.target.timeout_s)
            });
            card(
                ui,
                sk,
                "Quando encontrado",
                Some(
                    "Opcionalmente, clique no elemento que estava aguardando, em vez de apenas continuar.",
                ),
                |ui| {
                    indented(ui, sk, |ui| {
                        kit::checkbox(
                            ui,
                            sk,
                            &mut d.then.click,
                            "Click the text when it appears",
                            true,
                        );
                    });
                    if d.then.click {
                        click_row(ui, sk, &mut d.then);
                    }
                },
            );
        }
        Kind::DetectPixel(d) => {
            card(
                ui,
                sk,
                "O que procurar",
                Some("Waits until one screen pixel turns a given colour."),
                |ui| {
                    row(ui, sk, "Position", |ui| {
                        let w = sk.n("editors_num_w");
                        kit::unit(ui, sk, "X");
                        int(ui, sk, &mut d.target.x, 0.0, 32_000.0, w, "");
                        kit::unit(ui, sk, "Y");
                        int(ui, sk, &mut d.target.y, 0.0, 32_000.0, w, "");
                        let req = ScreenRequest::PickColour {
                            node: ed.id.to_string(),
                        };
                        pick_button(
                            ui,
                            ed,
                            "Selecionar pixel",
                            req,
                            "Aponte para o pixel desejado: X, Y e a cor serão preenchidos automaticamente.",
                        );
                    });
                    colour_row(ui, sk, &mut d.target.color, &mut d.target.tolerance);
                },
            );
            card(ui, sk, "Por quanto tempo esperar", None, |ui| {
                give_up(ui, sk, &mut d.target.timeout_s)
            });
            card(ui, sk, "Quando encontrado", None, |ui| {
                indented(ui, sk, |ui| {
                    kit::checkbox(
                        ui,
                        sk,
                        &mut d.then.click,
                        "Click the pixel when it matches",
                        true,
                    );
                });
            });
        }
        _ => {}
    }
}

/// The colour: a swatch, the hex field and the tolerance.
pub fn colour_row(ui: &mut Ui, sk: Skin, color: &mut String, tolerance: &mut u32) {
    row(ui, sk, "Colour", |ui| {
        let h = sk.n("control_h");
        let (r, _) = ui.allocate_exact_size(vec2(h, h), Sense::hover());
        let parsed = hex_to_rgb(color);
        let fill = parsed.map_or(sk.c("input_bg"), |c| Color32::from_rgb(c[0], c[1], c[2]));
        ui.painter().rect(
            r,
            sk.n("radius_control"),
            fill,
            Stroke::new(1.0, sk.c("border")),
            StrokeKind::Inside,
        );
        if parsed.is_none() {
            icons::warning(
                ui.painter(),
                icons::square_in(r, sk.n("icon")),
                sk.c("amber"),
            );
        }
        let field = kit::text_field(ui, sk, color, sk.n("editors_hex_w"), "#rrggbb");
        if parsed.is_none() && !color.trim().is_empty() {
            kit::tip(field, "Not a colour: write it as #rrggbb.");
        }
        kit::unit(ui, sk, "± tolerance");
        int(
            ui,
            sk,
            tolerance,
            0.0,
            255.0,
            sk.n("editors_small_w"),
            "How much each R/G/B channel may differ from the target colour (0 = exact).",
        );
    });
}
