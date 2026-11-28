use std::collections::BTreeMap;

use crate::domain::analysis::{AnalysisProgress, GameAnalysis, MoveCategory, MoveEvaluation, Phase};
use crate::domain::error::AppError;
use crate::domain::game::{Game, TimeClass, UserColor};
use crate::domain::sync::SyncProgress;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn from_code(code: &str) -> Self {
        if code == "ru" {
            Self::Ru
        } else {
            Self::En
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }
}

pub fn pick<'a>(lang: Lang, en: &'a str, ru: &'a str) -> &'a str {
    match lang {
        Lang::En => en,
        Lang::Ru => ru,
    }
}

pub fn plural_games(lang: Lang, count: u32) -> String {
    match lang {
        Lang::En => {
            if count == 1 {
                "1 game".to_string()
            } else {
                format!("{count} games")
            }
        }
        Lang::Ru => {
            let mod10 = count % 10;
            let mod100 = count % 100;
            let word = if mod10 == 1 && mod100 != 11 {
                "партия"
            } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
                "партии"
            } else {
                "партий"
            };
            format!("{count} {word}")
        }
    }
}

pub fn t_category(lang: Lang, cat: MoveCategory) -> &'static str {
    match (lang, cat) {
        (Lang::En, MoveCategory::Brilliant) => "Brilliant",
        (Lang::En, MoveCategory::Great) => "Great",
        (Lang::En, MoveCategory::Best) => "Best",
        (Lang::En, MoveCategory::Excellent) => "Excellent",
        (Lang::En, MoveCategory::Good) => "Good",
        (Lang::En, MoveCategory::Book) => "Book",
        (Lang::En, MoveCategory::Inaccuracy) => "Inaccuracy",
        (Lang::En, MoveCategory::Mistake) => "Mistake",
        (Lang::En, MoveCategory::Miss) => "Missed Win",
        (Lang::En, MoveCategory::Blunder) => "Blunder",
        (Lang::En, MoveCategory::Forced) => "Forced",
        (Lang::Ru, MoveCategory::Brilliant) => "Бриллиантовый",
        (Lang::Ru, MoveCategory::Great) => "Отличный",
        (Lang::Ru, MoveCategory::Best) => "Лучший",
        (Lang::Ru, MoveCategory::Excellent) => "Прекрасный",
        (Lang::Ru, MoveCategory::Good) => "Хороший",
        (Lang::Ru, MoveCategory::Book) => "Теория",
        (Lang::Ru, MoveCategory::Inaccuracy) => "Неточность",
        (Lang::Ru, MoveCategory::Mistake) => "Ошибка",
        (Lang::Ru, MoveCategory::Miss) => "Упущенный шанс",
        (Lang::Ru, MoveCategory::Blunder) => "Зевок",
        (Lang::Ru, MoveCategory::Forced) => "Единственный",
    }
}

pub fn t_phase(lang: Lang, phase: Phase) -> &'static str {
    match (lang, phase) {
        (Lang::En, Phase::Opening) => "Opening",
        (Lang::En, Phase::Middlegame) => "Middlegame",
        (Lang::En, Phase::Endgame) => "Endgame",
        (Lang::Ru, Phase::Opening) => "Дебют",
        (Lang::Ru, Phase::Middlegame) => "Миттельшпиль",
        (Lang::Ru, Phase::Endgame) => "Эндшпиль",
    }
}

pub fn t_time_class(lang: Lang, tc: Option<TimeClass>) -> &'static str {
    match (lang, tc) {
        (Lang::En, Some(TimeClass::Bullet)) => "Bullet",
        (Lang::En, Some(TimeClass::Blitz)) => "Blitz",
        (Lang::En, Some(TimeClass::Rapid)) => "Rapid",
        (Lang::En, Some(TimeClass::Classical)) => "Classical",
        (Lang::Ru, Some(TimeClass::Bullet)) => "Пуля",
        (Lang::Ru, Some(TimeClass::Blitz)) => "Блиц",
        (Lang::Ru, Some(TimeClass::Rapid)) => "Рапид",
        (Lang::Ru, Some(TimeClass::Classical)) => "Классика",
        (_, None) => "—",
    }
}

pub fn t_side(lang: Lang, white: bool) -> &'static str {
    match (lang, white) {
        (Lang::En, true) => "white",
        (Lang::En, false) => "black",
        (Lang::Ru, true) => "белые",
        (Lang::Ru, false) => "чёрные",
    }
}

pub fn t_outcome(lang: Lang, result: &str, user_color: UserColor) -> &'static str {
    match user_color {
        UserColor::White => match result {
            "1-0" => pick(lang, "Win", "Победа"),
            "0-1" => pick(lang, "Loss", "Поражение"),
            "1/2-1/2" => pick(lang, "Draw", "Ничья"),
            _ => "—",
        },
        UserColor::Black => match result {
            "0-1" => pick(lang, "Win", "Победа"),
            "1-0" => pick(lang, "Loss", "Поражение"),
            "1/2-1/2" => pick(lang, "Draw", "Ничья"),
            _ => "—",
        },
        UserColor::None => match result {
            "1-0" => "1-0",
            "0-1" => "0-1",
            "1/2-1/2" => "½-½",
            _ => "*",
        },
    }
}

pub fn format_template(template: &str, params: &BTreeMap<String, String>) -> String {
    let mut out = template.to_string();
    for (k, v) in params {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

pub fn t_coach(lang: Lang, tag: &str, params: &BTreeMap<String, String>) -> Option<String> {
    let tpl = match (lang, tag) {
        (Lang::En, "brilliant_sacrifice") => {
            "Brilliant sacrifice: {playedSan} gives up material but keeps a strong evaluation. Main line: {line}."
        }
        (Lang::En, "strong_continuation") => {
            "The strongest continuation {playedSan} keeps the advantage. Key line: {line}."
        }
        (Lang::En, "allowed_mate") => {
            "Allows a forced mate in {distance}. Instead of {playedSan}, {bestSan} was more precise."
        }
        (Lang::En, "missed_mate") => {
            "A forced mate in {distance} was missed. Instead of {playedSan}, {bestSan} was winning."
        }
        (Lang::En, "hung_piece") => {
            "Material loss: after {playedSan} a piece is left undefended; the opponent's main line gives at least {pawns} pawns. More precise was {bestSan}."
        }
        (Lang::En, "missed_tactic") => {
            "A tactical strike was missed: {bestSan} won about {pawns} pawns of material."
        }
        (Lang::En, "king_safety") => {
            "The king's cover is weakened: {playedSan} creates immediate threats; the opponent replies with check. Safer was {bestSan}."
        }
        (Lang::En, "positional_concession") => {
            "Positional concession: a loss of {pawns} pawns of evaluation and control of key squares. More precise was {bestSan}."
        }
        (Lang::Ru, "brilliant_sacrifice") => {
            "Бриллиантовая жертва: {playedSan} отдаёт материал, но сохраняет сильную оценку. Главная линия: {line}."
        }
        (Lang::Ru, "strong_continuation") => {
            "Сильнейшее продолжение {playedSan} сохраняет перевес. Ключевая линия: {line}."
        }
        (Lang::Ru, "allowed_mate") => {
            "Позволяет форсированный мат в {distance}. Вместо {playedSan} точнее было {bestSan}."
        }
        (Lang::Ru, "missed_mate") => {
            "Упущен форсированный мат в {distance}. Вместо {playedSan} выигрывало {bestSan}."
        }
        (Lang::Ru, "hung_piece") => {
            "Потеря материала: после {playedSan} фигура остаётся без защиты; главная линия соперника даёт не менее {pawns} пешки. Точнее было {bestSan}."
        }
        (Lang::Ru, "missed_tactic") => {
            "Упущен тактический удар: {bestSan} давал выигрыш материала около {pawns} пешки."
        }
        (Lang::Ru, "king_safety") => {
            "Ослабление прикрытия короля: {playedSan} создаёт прямые угрозы, соперник отвечает шахом. Надёжнее было {bestSan}."
        }
        (Lang::Ru, "positional_concession") => {
            "Позиционная уступка: потеря {pawns} оценки и контроля над ключевыми полями. Точнее было {bestSan}."
        }
        _ => return None,
    };
    Some(format_template(tpl, params))
}

pub fn build_game_summary(
    lang: Lang,
    analysis: &GameAnalysis,
    game: &Game,
    moves: &[MoveEvaluation],
) -> String {
    let mut parts: Vec<String> = Vec::new();
    match (&game.eco, &game.opening_name) {
        (Some(eco), Some(name)) if !eco.is_empty() && !name.is_empty() => parts.push(match lang {
            Lang::En => format!("Opening: {eco} «{name}»."),
            Lang::Ru => format!("Дебют: {eco} «{name}»."),
        }),
        (Some(eco), _) if !eco.is_empty() => parts.push(match lang {
            Lang::En => format!("Opening: {eco}."),
            Lang::Ru => format!("Дебют: {eco}."),
        }),
        (_, Some(name)) if !name.is_empty() => parts.push(match lang {
            Lang::En => format!("Opening: {name}."),
            Lang::Ru => format!("Дебют: {name}."),
        }),
        _ => {}
    }

    let opponent = if game.user_color == UserColor::Black {
        &game.white_username
    } else {
        &game.black_username
    };
    if game.result == "1/2-1/2" {
        parts.push(match lang {
            Lang::En => format!(
                "{} — {} ended in a draw.",
                game.white_username, game.black_username
            ),
            Lang::Ru => format!(
                "Партия {} — {} завершилась вничью.",
                game.white_username, game.black_username
            ),
        });
    } else if game.user_color == UserColor::White {
        if game.result == "1-0" {
            parts.push(match lang {
                Lang::En => format!("You played White and beat {opponent}."),
                Lang::Ru => format!("Вы играли белыми и победили соперника {opponent}."),
            });
        } else {
            parts.push(match lang {
                Lang::En => format!("You played White and lost to {opponent}."),
                Lang::Ru => format!("Вы играли белыми и уступили сопернику {opponent}."),
            });
        }
    } else if game.user_color == UserColor::Black {
        if game.result == "0-1" {
            parts.push(match lang {
                Lang::En => format!("You played Black and beat {opponent}."),
                Lang::Ru => format!("Вы играли чёрными и победили соперника {opponent}."),
            });
        } else {
            parts.push(match lang {
                Lang::En => format!("You played Black and lost to {opponent}."),
                Lang::Ru => format!("Вы играли чёрными и уступили сопернику {opponent}."),
            });
        }
    } else {
        parts.push(match lang {
            Lang::En => format!(
                "{} — {} ended {}.",
                game.white_username, game.black_username, game.result
            ),
            Lang::Ru => format!(
                "Партия {} — {} завершилась со счётом {}.",
                game.white_username, game.black_username, game.result
            ),
        });
    }

    if game.user_color != UserColor::None {
        let is_black = game.user_color == UserColor::Black;
        let acc = if is_black {
            analysis.black_accuracy
        } else {
            analysis.white_accuracy
        };
        let acpl = if is_black {
            analysis.black_acpl
        } else {
            analysis.white_acpl
        };
        if let Some(acc) = acc {
            if let Some(acpl) = acpl {
                parts.push(match lang {
                    Lang::En => format!("Your move accuracy was {acc:.1}% (ACPL {acpl:.1})."),
                    Lang::Ru => format!("Точность ваших ходов — {acc:.1}% (ACPL {acpl:.1})."),
                });
            } else {
                parts.push(match lang {
                    Lang::En => format!("Your move accuracy was {acc:.1}%."),
                    Lang::Ru => format!("Точность ваших ходов — {acc:.1}%."),
                });
            }
        }

        let counts = if is_black {
            &analysis.counts.black
        } else {
            &analysis.counts.white
        };
        let error_cats = [
            MoveCategory::Blunder,
            MoveCategory::Mistake,
            MoveCategory::Miss,
            MoveCategory::Inaccuracy,
        ];
        let err_parts: Vec<String> = error_cats
            .iter()
            .filter_map(|&cat| {
                let n = counts.get(&cat).copied().unwrap_or(0);
                (n > 0).then(|| format!("{}: {n}", t_category(lang, cat)))
            })
            .collect();
        if err_parts.is_empty() {
            parts.push(
                pick(
                    lang,
                    "No serious errors were found — a clean game.",
                    "Грубых ошибок не обнаружено — партия проведена чисто.",
                )
                .to_string(),
            );
        } else {
            let joined = err_parts.join(", ");
            parts.push(match lang {
                Lang::En => format!("Weak spot: {joined}."),
                Lang::Ru => format!("Слабое место — {joined}."),
            });
        }

        let phases = if is_black {
            [
                (Phase::Opening, analysis.black_opening_acc),
                (Phase::Middlegame, analysis.black_middlegame_acc),
                (Phase::Endgame, analysis.black_endgame_acc),
            ]
        } else {
            [
                (Phase::Opening, analysis.white_opening_acc),
                (Phase::Middlegame, analysis.white_middlegame_acc),
                (Phase::Endgame, analysis.white_endgame_acc),
            ]
        };
        if let Some((phase, acc)) = phases
            .into_iter()
            .filter_map(|(p, v)| v.map(|val| (p, val)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            let p_name = t_phase(lang, phase);
            parts.push(match lang {
                Lang::En => format!("Lowest accuracy in the {p_name}: {acc:.1}%."),
                Lang::Ru => format!("Наименьшая точность в фазе «{p_name}» — {acc:.1}%."),
            });
        }
    }

    let (trouble, impulsive) = if game.user_color == UserColor::None {
        (0, 0)
    } else {
        let target_color = if game.user_color == UserColor::Black {
            crate::domain::game::Color::Black
        } else {
            crate::domain::game::Color::White
        };
        let mut t = 0usize;
        let mut i = 0usize;
        for mv in moves {
            if mv.player_color == target_color {
                match mv.time_flag {
                    crate::domain::phase::TimeFlag::TimeTrouble => t += 1,
                    crate::domain::phase::TimeFlag::ImpulsiveError => i += 1,
                    _ => {}
                }
            }
        }
        (t, i)
    };
    if analysis.key_moments_count > 0 {
        let count = analysis.key_moments_count;
        parts.push(match lang {
            Lang::En => format!(
                "Key moments: {count}. Time-trouble moves: {trouble}, impulsive errors: {impulsive}."
            ),
            Lang::Ru => format!(
                "Ключевых моментов: {count}. В цейтноте пройдено ходов: {trouble}, поспешных ошибок: {impulsive}."
            ),
        });
    } else {
        parts.push(
            pick(
                lang,
                "No key turning points were recorded.",
                "Ключевых переломных моментов не зафиксировано.",
            )
            .to_string(),
        );
    }
    parts.join(" ")
}

pub fn sync_progress_label(lang: Lang, p: &SyncProgress) -> String {
    match p.phase.as_str() {
        "archives" => pick(
            lang,
            "Fetching archive list…",
            "Получение списка архивов…",
        )
        .to_string(),
        "archive" => match lang {
            Lang::En => format!(
                "Archive {} of {} · {} games imported",
                p.archives_done, p.archives_total, p.games_imported
            ),
            Lang::Ru => format!(
                "Архив {} из {} · импортировано {} партий",
                p.archives_done, p.archives_total, p.games_imported
            ),
        },
        "download" => pick(lang, "Downloading games…", "Загрузка партий…").to_string(),
        "parse" => pick(lang, "Parsing PGN…", "Разбор PGN…").to_string(),
        "import" => pick(lang, "Importing games…", "Импорт партий…").to_string(),
        "done" => {
            if p.games_imported > 0 {
                match lang {
                    Lang::En => format!("Synchronization complete: +{} games", p.games_imported),
                    Lang::Ru => format!("Синхронизация завершена: +{} партий", p.games_imported),
                }
            } else {
                pick(lang, "No new games", "Новых партий нет").to_string()
            }
        }
        _ => p.message.clone(),
    }
}

pub fn analysis_progress_label(lang: Lang, p: &AnalysisProgress) -> String {
    match p.stage.as_str() {
        "prepare" => pick(
            lang,
            "Parsing PGN and preparing positions…",
            "Разбор PGN и подготовка позиций…",
        )
        .to_string(),
        "engine" => match lang {
            Lang::En => format!("Stockfish: position {} of {}", p.ply, p.total),
            Lang::Ru => format!("Stockfish: позиция {} из {}", p.ply, p.total),
        },
        "aggregate" => pick(
            lang,
            "Classifying moves and computing metrics…",
            "Классификация ходов и расчёт метрик…",
        )
        .to_string(),
        "save" => pick(
            lang,
            "Saving analysis to the local database…",
            "Сохранение анализа в локальную базу…",
        )
        .to_string(),
        "done" => pick(lang, "Analysis complete", "Анализ завершён").to_string(),
        _ => p.message.clone(),
    }
}

pub fn error_message(lang: Lang, err: &AppError) -> String {
    let prefix = match err {
        AppError::Database(_) => pick(lang, "Database error", "Ошибка базы данных"),
        AppError::Io(_) => pick(lang, "File access error", "Ошибка доступа к файлу"),
        AppError::Network(_) => pick(lang, "Network error", "Сетевая ошибка"),
        AppError::Engine(_) => pick(lang, "Engine error", "Ошибка движка"),
        AppError::Parse(_) => pick(lang, "Could not parse the data", "Не удалось разобрать данные"),
        AppError::NotFound(_) => pick(lang, "Not found", "Не найдено"),
        AppError::Validation(_) => pick(lang, "Invalid input", "Некорректные данные"),
        AppError::RateLimited(_) => {
            return pick(
                lang,
                "Rate limit exceeded. Try again later.",
                "Превышен лимит запросов. Попробуйте позже.",
            )
            .to_string()
        }
        AppError::Busy(_) => pick(lang, "The engine is busy", "Движок занят"),
        AppError::Cancelled(_) => return pick(lang, "Cancelled", "Отменено").to_string(),
        AppError::Internal(_) => pick(lang, "Internal error", "Внутренняя ошибка"),
    };
    format!("{prefix}: {err}")
}
