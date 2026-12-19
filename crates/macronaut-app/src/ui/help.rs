// SPDX-License-Identifier: GPL-3.0-or-later
//! Help: how scripts work, in the words of 2.3.7's help box, plus the
//! auto-clicker drawer of the one window and the canvas gestures.

use crate::ui::kit::{self, Outcome, Skin};
use egui::{Color32, Context, Id, Rect, Sense, TextFormat, Ui, pos2, text::LayoutJob, vec2};

/// One block of the help text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// A section heading.
    Heading(&'static str),
    /// A paragraph; `**` toggles bold.
    Para(&'static str),
    /// A bulleted line; `**` toggles bold.
    Bullet(&'static str),
}

/// The text, top to bottom. `{hotkey}` is replaced by the Start / Stop key.
pub const TEXT: &[Block] = &[
    Block::Heading("O que é uma etapa"),
    Block::Para(
        "Uma **etapa** é uma ação que o Macronaut executa: clicar, pressionar uma tecla, digitar texto, rolar, arrastar ou aguardar. \\
         Cada etapa aparece como um bloco no painel. Clique duas vezes em um bloco para editá-lo.",
    ),
    Block::Heading("Como as conexões definem a ordem"),
    Block::Para(
        "Os scripts começam no bloco **Início** e seguem pelas conexões. Arraste o ponto à direita de um bloco até a borda esquerda do próximo. \\
         A próxima etapa conectada será executada em seguida. Um bloco sem conexão de saída encerra o script.",
    ),
    Block::Heading("Como funciona a repetição"),
    Block::Para(
        "O bloco **Repetir** executa novamente tudo o que estiver conectado à saída **corpo**. Conecte a última etapa do corpo de volta ao bloco Repetir. \\
         Quando a repetição atingir o limite, o fluxo seguirá pela saída **concluído**.",
    ),
    Block::Bullet("**Repetir N vezes**: quantidade fixa de repetições."),
    Block::Bullet("**Enquanto / Até**: continua enquanto (ou até que) uma condição seja verdadeira."),
    Block::Bullet("**Sempre**: continua até que você pressione a tecla de parada."),
    Block::Para("Toda repetição possui um limite de segurança para evitar execuções intermináveis causadas por enganos."),
    Block::Heading("Etapas Detectar: encontrado e não encontrado"),
    Block::Para(
        "A etapa **Detectar** reage ao que aparece na tela. Ela procura uma **imagem** (capturada por você), um **texto** (lido em uma região) ou um **pixel** de determinada cor em uma posição.",
    ),
    Block::Bullet("Se encontrar o alvo, o script continua pela saída normal **saída**."),
    Block::Bullet(
        "Se não encontrar dentro do tempo limite, o script segue pela saída **erro** (marcada com um aviso). Conecte essa saída à ação alternativa, por exemplo, Aguardar e depois voltar à etapa Detectar para tentar novamente.",
    ),
    Block::Bullet("Se não houver conexão na saída de erro, o script será interrompido."),
    Block::Para(
        "Coloque uma etapa Detectar no início de uma repetição para que o fluxo reaja ao que aparece na tela, em vez de executar ações sem verificar.",
    ),
    Block::Heading("Scripts de exemplo"),
    Block::Para(
        "Abra a biblioteca de scripts para encontrar os exemplos incluídos no Macronaut: **Autoclicker** e **Movimento ocioso**, que evita que um jogo encerre sua sessão por inatividade. Abra um deles para conhecer os blocos e conexões; depois, copie e adapte como desejar.",
    ),
    Block::Heading("O autoclicker"),
    Block::Para(
        "O **Autoclicker**, na parte inferior da coluna esquerda, realiza cliques sem precisar de um script. Clique para abrir o painel, configure o intervalo e a posição dos cliques e pressione **Iniciar**. Com o painel aberto, {hotkey} inicia e interrompe o autoclicker; com ele fechado, {hotkey} executa o script no painel.",
    ),
    Block::Heading("No painel de edição"),
    Block::Bullet("**Arraste uma área vazia** para mover a visualização; a **roda do mouse** aproxima ou afasta."),
    Block::Bullet("**Arraste um bloco** para movê-lo; ele se ajusta à grade."),
    Block::Bullet("**Arraste com o botão direito** de um bloco até outro para conectar a primeira saída; repita para remover a conexão."),
    Block::Bullet("**Ctrl + arrastar** seleciona uma área; **C** cria uma caixa de comentário ao redor da seleção."),
    Block::Bullet("**Clique duas vezes em uma conexão** para adicionar uma curva."),
    Block::Bullet("**Solte uma conexão em uma área vazia** para escolher a etapa de destino; digite a letra sublinhada para selecionar pelo teclado."),
    Block::Bullet(
        "**Ctrl+Shift+letra** adiciona uma etapa após a selecionada ou na posição do cursor: **C** Clique, **T** Digitar, **W** Aguardar, **D** Detectar, **I** Se / Senão, **L** Repetir, **S** Definir variável, **G** Ir para, **E** Fim.",
    ),
    Block::Bullet("**Ctrl+C**, **Ctrl+V**, **Ctrl+D** copiam, colam e duplicam; **Delete** remove."),
    Block::Bullet("**Ctrl+Z** desfaz, **Ctrl+Y** (ou **Ctrl+Shift+Z**) refaz; **Ctrl+S** salva o script."),
];

/// The help panel, titled as 2.3.7's help box.
pub fn show(ctx: &Context, sk: Skin, id: Id, open: bool, bounds: Rect, hotkey: &str) -> Outcome {
    let size = vec2(sk.n("library_help_w"), sk.n("library_help_h"));
    kit::panel(
        ctx,
        sk,
        id,
        open,
        bounds,
        size,
        "Ajuda: etapas, repetições e detecção",
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("help-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| body(ui, sk, hotkey));
        },
    )
}

/// The text, drawn into `ui`.
pub fn body(ui: &mut Ui, sk: Skin, hotkey: &str) {
    ui.spacing_mut().item_spacing.y = sk.n("gap_xs");
    let mut first = true;
    for block in TEXT {
        match block {
            Block::Heading(t) => {
                if !first {
                    ui.add_space(sk.n("gap_m"));
                }
                ui.label(
                    egui::RichText::new(*t)
                        .font(sk.bold(sk.n("font_primary")))
                        .color(sk.c("text")),
                );
            }
            Block::Para(t) => paragraph(ui, sk, &t.replace("{hotkey}", hotkey), false),
            Block::Bullet(t) => paragraph(ui, sk, &t.replace("{hotkey}", hotkey), true),
        }
        first = false;
    }
    ui.add_space(sk.n("gap_m"));
}

/// `text` as a layout job: `**` toggles bold, wrapped at `width`.
pub fn markup(sk: Skin, text: &str, width: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (i, part) in text.split("**").enumerate() {
        if part.is_empty() {
            continue;
        }
        let size = sk.n("font_control");
        let font = if i % 2 == 1 {
            sk.bold(size)
        } else {
            sk.font(size)
        };
        job.append(
            part,
            0.0,
            TextFormat {
                font_id: font,
                color,
                line_height: Some(size * 1.45),
                ..Default::default()
            },
        );
    }
    job.wrap.max_width = width;
    job
}

/// One paragraph, or one bulleted line indented under a small dot.
fn paragraph(ui: &mut Ui, sk: Skin, text: &str, bullet: bool) {
    let indent = if bullet { sk.n("gap_l") } else { 0.0 };
    let width = ui.available_width() - indent - sk.n("gap_s");
    let galley = ui
        .painter()
        .layout_job(markup(sk, text, width, sk.c("text")));
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), Sense::hover());
    if bullet {
        let line = galley.rows.first().map_or(galley.size().y, |r| r.height());
        ui.painter().circle_filled(
            pos2(rect.min.x + indent / 2.0 - 2.0, rect.min.y + line / 2.0),
            2.0,
            sk.c("accent"),
        );
    }
    ui.painter()
        .galley(rect.min + vec2(indent, 0.0), galley, sk.c("text"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_help_keeps_the_words_of_2_3_7() {
        let all: String = TEXT
            .iter()
            .map(|b| match b {
                Block::Heading(t) | Block::Para(t) | Block::Bullet(t) => *t,
            })
            .collect::<Vec<_>>()
            .join(" ");
        for phrase in [
            "Uma **etapa** é uma ação que o Macronaut executa",
            "Um bloco sem conexão de saída encerra o script.",
            "limite de segurança para evitar execuções intermináveis",
            "A etapa **Detectar** reage ao que aparece na tela.",
            "o fluxo reaja ao que aparece na tela",
            "**Autoclicker** e **Movimento ocioso**",
        ] {
            assert!(all.contains(phrase), "{phrase}");
        }
        assert!(!all.contains("Click 100 times"));
        assert!(!all.contains("Example - "));
        assert!(!all.contains("watches the screen"));
        assert!(!all.contains("waits for the screen"));
        assert!(!all.contains("Pro"));
    }

    #[test]
    fn bold_marks_alternate() {
        let d = crate::theme::Design::load().unwrap();
        let sk = Skin::new(&d, d.theme("cosmic"));
        let job = markup(sk, "a **b** c", 200.0, Color32::WHITE);
        assert_eq!(job.text, "a b c");
        assert_eq!(job.sections.len(), 3);
        assert_eq!(
            job.sections[1].format.font_id,
            sk.bold(sk.n("font_control"))
        );
    }
}
