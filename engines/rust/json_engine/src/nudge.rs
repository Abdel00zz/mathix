//! Rappels d'étude : de la progression de l'élève à quelques notifications utiles.
//!
//! Le planificateur est **pur** : il reçoit l'état des chapitres (progression, rétention
//! estimée, dernière activité) et rend une liste de rappels candidats, chacun daté
//! (`notBefore`), priorisé et muni d'un délai de répit (`cooldownH`). Le Service Worker
//! choisit ensuite, au moment où le système le réveille, **un seul** rappel parmi ceux qui
//! sont mûrs, dans le créneau choisi par l'élève (voir `sw.js`).
//!
//! Principes pédagogiques retenus :
//! - **répétition espacée** : un chapitre est rappelé quand sa rétention estimée passe sous
//!   le seuil (`dueAt` du modèle de rétention), même si l'élève n'a pas rouvert l'appli ;
//! - **effet de test** : après une fiche lue, on propose le quiz plutôt qu'une relecture ;
//! - **une nuit de sommeil** avant de reprendre une même tâche (≈ 16 à 20 h) ;
//! - **reprise sans culpabilité** après quelques jours d'absence ;
//! - un message dit toujours *quoi faire* et *combien de temps* (« 10 minutes »).

use serde_json::{Value, json};

const HOUR_MS: u64 = 3_600_000;
const DAY_MS: u64 = 24 * HOUR_MS;
const MAX_TITLE_CHARS: usize = 34;
const MAX_DUE: usize = 3;

#[derive(Clone, Debug)]
struct Chapter {
    id: String,
    title: String,
    rev_path: String,
    quiz_path: String,
    rev_pct: u64,
    quiz_best: Option<u64>,
    ex_done: u64,
    ex_total: u64,
    quiz_open: bool,
    ex_open: bool,
    status: String,
    due_at: u64,
    last_at: u64,
}

impl Chapter {
    fn from_value(v: &Value) -> Option<Self> {
        let id = v.get("id").and_then(Value::as_str)?.trim().to_string();
        if id.is_empty() || v.get("allowed").and_then(Value::as_bool) == Some(false) {
            return None;
        }
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
        let n = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
        let title = s("title");
        Some(Chapter {
            title: if title.is_empty() { id.clone() } else { title },
            id,
            rev_path: s("revPath"),
            quiz_path: s("quizPath"),
            rev_pct: n("revPct").min(100),
            quiz_best: v.get("quizBest").and_then(Value::as_u64).map(|p| p.min(100)),
            ex_done: n("exDone"),
            ex_total: n("exTotal"),
            quiz_open: v.get("quizOpen").and_then(Value::as_bool).unwrap_or(true),
            ex_open: v.get("exOpen").and_then(Value::as_bool).unwrap_or(true),
            status: s("status"),
            due_at: n("dueAt"),
            last_at: n("lastAt"),
        })
    }

    fn started(&self) -> bool {
        self.rev_pct > 0 || self.quiz_best.is_some() || self.ex_done > 0 || self.last_at > 0
    }
    /// Son cours est une leçon animée, et non une fiche.
    fn lecon_animee(&self) -> bool {
        self.rev_path.contains("/animations/")
    }
    fn has_quiz(&self) -> bool {
        !self.quiz_path.is_empty() && self.quiz_open
    }
    fn has_exercises(&self) -> bool {
        self.ex_total > 0 && self.ex_open
    }
}

/// Titre de chapitre raccourci pour tenir dans une notification (coupure sur un mot).
fn short_title(t: &str) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() <= MAX_TITLE_CHARS {
        return t;
    }
    let cut: String = t.chars().take(MAX_TITLE_CHARS).collect();
    let cut = match cut.rfind(' ') {
        Some(i) if i > MAX_TITLE_CHARS / 2 => cut[..i].to_string(),
        _ => cut,
    };
    format!("{}…", cut.trim_end_matches([' ', ',', ';', ':', '-']))
}

/// Ce que dit un rappel quand le cours du chapitre est une leçon animée : on la regarde, on n'y remplit pas de trous.
const LECON_ANIMEE: [(&str, &str); 13] = [
    ("Relis la fiche 5 minutes", "Revois un passage de la leçon"),
    ("Ta fiche «", "Ta leçon «"),
    ("Encore un quart d’heure pour la terminer, puis le quiz", "Le film reprend là où tu l’as laissé, puis le quiz"),
    ("Fiche lue", "Leçon suivie"),
    ("points clés de la fiche", "points clés de la leçon"),
    ("Commence par la fiche de cours : 15 minutes de lecture active, en complétant les trous au fil du texte.", "Commence par la leçon animée : le film s’arrête pour te poser ses questions."),
    ("Ouvre la fiche de cours : 15 minutes suffisent", "Ouvre la leçon animée : 10 minutes suffisent"),
    ("أعد قراءة الملخص 5 دقائق", "أعد مشاهدة مقطع من الدرس"),
    ("ربع ساعة أخرى لإنهائه، ثم", "يستأنف الفيلم من حيث توقفت، ثم"),
    ("قرأت الملخص", "شاهدت الدرس"),
    ("ابدأ بملخص الدرس: 15 دقيقة من القراءة النشطة مع ملء الفراغات.", "ابدأ بالدرس المتحرّك: يتوقف الفيلم ليطرح عليك أسئلته."),
    ("افتح ملخص الدرس: 15 دقيقة تكفي", "افتح الدرس المتحرّك: 10 دقائق تكفي"),
    ("الملخص", "الدرس"),
];

struct Urls<'a> {
    class_id: &'a str,
}

impl Urls<'_> {
    fn home(&self) -> String {
        format!("#/eleve/{}", self.class_id)
    }
    fn revision(&self, c: &Chapter) -> String {
        if c.rev_path.is_empty() {
            self.home()
        } else {
            let page = if c.lecon_animee() { "animation" } else { "revision" };
            format!("#/eleve/{}/{page}/{}/{}", self.class_id, c.id, c.rev_path)
        }
    }
    fn quiz(&self, c: &Chapter) -> String {
        if c.has_quiz() {
            format!("#/eleve/{}/quiz/{}/{}", self.class_id, c.id, c.quiz_path)
        } else {
            self.revision(c)
        }
    }
    fn exercises(&self, c: &Chapter) -> String {
        format!("#/eleve/{}/exercices/{}", self.class_id, c.id)
    }
}

/// Textes des rappels, en français (tutoiement, comme le reste de l'espace élève) ou en arabe.
/// Renvoie `(titre, corps)`.
fn text(kind: &str, ar: bool, t: &str, a: u64, b: u64) -> (String, String) {
    let fr = |ti: String, bo: String| (ti, bo);
    if ar {
        return match kind {
            "fragile" => (format!("«{t}» يستحق مراجعة هادئة"), "تعثّرت محاولاتك الأخيرة. أعد قراءة الملخص 5 دقائق ثم أعد الاختبار: بمراجعة الأخطاء نتقدّم أكثر.".into()),
            "due" => (format!("«{t}» بدأ يُنسى"), "هذا هو الوقت المناسب للمراجعة: اختبار من 10 دقائق الآن يثبّت الدرس لأسابيع.".into()),
            "comeback" => ("نعود بهدوء؟".into(), format!("أيام قليلة بدون رياضيات، هذا يحدث. 10 دقائق على «{t}» تكفي للانطلاق من جديد.")),
            "sheet" => (format!("ملخص «{t}» في انتظارك"), format!("وصلت إلى {a}٪. ربع ساعة أخرى لإنهائه، ثم الاختبار للتحقق.")),
            "quiz-first" => ("قرأت الملخص: حان وقت الاختبار".into(), format!("اختبار نفسك يثبّت أفضل من إعادة القراءة. أسئلة قصيرة حول «{t}»، والأخطاء جزء من التعلّم.")),
            "quiz-retry" => (format!("محاولة ثانية في «{t}»؟"), format!("نتيجة اختبارك {a}٪. راجع النقاط الأساسية في الملخص ثم أعد المحاولة: المحاولة الثانية غالبًا أفضل بكثير.")),
            "ex-start" => ("من الدرس إلى المنهجية".into(), format!("نجحت في اختبار «{t}» ({a}٪). تمرين أول لتنتقل من «أفهم» إلى «أعرف كيف أحل».")),
            "ex-continue" => (format!("تمرين إضافي في «{t}»؟"), format!("أنجزت {a} من {b} تمارين. تمرين واحد اليوم وتترسّخ المنهجية.")),
            "next" => (format!("الخطوة التالية: «{t}»"), "ابدأ بملخص الدرس: 15 دقيقة من القراءة النشطة مع ملء الفراغات.".into()),
            "first" => (format!("الخطوة الأولى: «{t}»"), "افتح ملخص الدرس: 15 دقيقة تكفي للبدء، ومن هنا يُبنى مسارك.".into()),
            _ => ("الباكالوريا تقترب".into(), "موضوع امتحان في وقت محدد هذا الأسبوع: إنه التدريب الأكثر فائدة في هذه المرحلة.".into()),
        };
    }
    match kind {
        "fragile" => fr(
            format!("« {t} » mérite une reprise"),
            "Tes derniers essais ont accroché. Relis la fiche 5 minutes, puis refais le quiz : c’est en reprenant ses erreurs qu’on progresse le plus.".into(),
        ),
        "due" => fr(
            format!("« {t} » commence à s’effacer"),
            "C’est le bon moment pour réviser : un quiz de 10 minutes maintenant fixe le chapitre pour plusieurs semaines.".into(),
        ),
        "comeback" => fr(
            "On reprend en douceur ?".into(),
            format!("Quelques jours sans maths, ça arrive. 10 minutes sur « {t} » suffisent pour relancer la machine."),
        ),
        "sheet" => fr(
            format!("Ta fiche « {t} » t’attend"),
            format!("Tu en es à {a} %. Encore un quart d’heure pour la terminer, puis le quiz pour vérifier ce qui est acquis."),
        ),
        "quiz-first" => fr(
            "Fiche lue : place au quiz".into(),
            format!("Se tester ancre mieux que relire. Quelques questions sur « {t} », sans pression : les erreurs servent à apprendre."),
        ),
        "quiz-retry" => fr(
            format!("Deuxième essai sur « {t} » ?"),
            format!("Ton quiz était à {a} %. Revois les points clés de la fiche, puis retente : le deuxième essai est souvent bien meilleur."),
        ),
        "ex-start" => fr(
            "Du cours à la méthode".into(),
            format!("Quiz réussi sur « {t} » ({a} %). Un premier exercice pour passer de « je comprends » à « je sais faire »."),
        ),
        "ex-continue" => fr(
            format!("Un exercice de plus en « {t} » ?"),
            format!(
                "{a} exercice{s} validé{s} sur {b}. Un seul aujourd’hui, et la méthode s’installe.",
                s = if a > 1 { "s" } else { "" }
            ),
        ),
        "next" => fr(
            format!("Prochaine étape : « {t} »"),
            "Commence par la fiche de cours : 15 minutes de lecture active, en complétant les trous au fil du texte.".into(),
        ),
        "first" => fr(
            format!("Premier pas : « {t} »"),
            "Ouvre la fiche de cours : 15 minutes suffisent pour démarrer, et ton parcours se construit à partir de là.".into(),
        ),
        _ => fr(
            "Le bac approche".into(),
            "Un sujet d’annale en temps limité cette semaine : c’est l’entraînement le plus rentable à ce stade.".into(),
        ),
    }
}

/// Construit les rappels candidats. Entrée :
/// `{ lang, now, classId, examSeason, chapters: [{ id, title, revPath, quizPath, revPct,
///   quizBest?, exDone, exTotal, quizOpen, exOpen, allowed, status, dueAt, lastAt }] }`
/// (chapitres dans l'ordre du programme). Sortie : `{ ok, lastStudyAt, candidates: [...] }`.
pub fn plan(input: &Value) -> Value {
    let now = input.get("now").and_then(Value::as_u64).unwrap_or(0);
    let ar = input.get("lang").and_then(Value::as_str) == Some("ar");
    let class_id = input.get("classId").and_then(Value::as_str).unwrap_or("").trim();
    let exam_season = input.get("examSeason").and_then(Value::as_bool).unwrap_or(false);
    let chapters: Vec<Chapter> = input
        .get("chapters")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Chapter::from_value).collect())
        .unwrap_or_default();
    if class_id.is_empty() || chapters.is_empty() || now == 0 {
        return json!({ "ok": true, "lastStudyAt": 0, "candidates": [] });
    }
    let urls = Urls { class_id };
    let last_study = chapters.iter().map(|c| c.last_at).max().unwrap_or(0);
    let mut out: Vec<Value> = Vec::new();
    let mut push = |kind: &str, c: Option<&Chapter>, url: String, not_before: u64, priority: u64, cooldown_h: u64, a: u64, b: u64| {
        let t = c.map(|c| short_title(&c.title)).unwrap_or_default();
        let (mut title, mut body) = text(kind, ar, &t, a, b);
        if c.is_some_and(Chapter::lecon_animee) {
            for (fiche, lecon) in LECON_ANIMEE {
                title = title.replace(fiche, lecon);
                body = body.replace(fiche, lecon);
            }
            if ar && kind == "sheet" {
                title = title.replacen("ملخص", "درس", 1);
            }
        }
        let id = match c {
            Some(c) => format!("{kind}:{}", c.id),
            None => kind.to_string(),
        };
        out.push(json!({
            "id": id,
            "kind": kind,
            "title": title,
            "body": body,
            "url": url,
            "notBefore": not_before,
            "priority": priority,
            "cooldownH": cooldown_h,
        }));
    };

    // Chapitres touchés, du plus récent au plus ancien : la dynamique en cours d'abord.
    let mut recent: Vec<&Chapter> = chapters.iter().filter(|c| c.started()).collect();
    recent.sort_by(|x, y| y.last_at.cmp(&x.last_at));
    let after_night = |c: &Chapter, h: u64| c.last_at.max(now.saturating_sub(DAY_MS)) + h * HOUR_MS;

    // 1. Répétition espacée : fragile (échecs répétés) puis révision due, datée à l'échéance.
    for c in recent.iter().filter(|c| c.status == "fragile").take(1) {
        push("fragile", Some(c), urls.revision(c), after_night(c, 18), 90, 48, 0, 0);
    }
    let mut due: Vec<&Chapter> = chapters
        .iter()
        // Seul ce qui a été appris (fiche lue, quiz ou exercices) peut « s'effacer » :
        // une fiche entamée relève de « termine ta fiche », pas de la révision espacée.
        .filter(|c| c.due_at > 0 && matches!(c.status.as_str(), "a-revoir" | "a-consolider" | "solide"))
        .filter(|c| c.rev_pct >= 80 || c.quiz_best.is_some() || c.ex_done > 0)
        .collect();
    due.sort_by_key(|c| c.due_at);
    for c in due.into_iter().take(MAX_DUE) {
        push("due", Some(c), urls.quiz(c), c.due_at.max(c.last_at + 16 * HOUR_MS), 85, 72, 0, 0);
    }

    // 2. Le chapitre en cours : une seule prochaine action, la plus juste.
    let mut current_target: Option<&Chapter> = None;
    for c in &recent {
        let step = if c.rev_pct > 0 && c.rev_pct < 80 {
            Some(("sheet", urls.revision(c), 20, 70, 48, c.rev_pct, 0))
        } else if c.rev_pct >= 80 && c.quiz_best.is_none() && c.has_quiz() {
            Some(("quiz-first", urls.quiz(c), 16, 75, 48, 0, 0))
        } else if matches!(c.quiz_best, Some(p) if p < 60) && c.has_quiz() {
            Some(("quiz-retry", urls.quiz(c), 20, 72, 72, c.quiz_best.unwrap_or(0), 0))
        } else if matches!(c.quiz_best, Some(p) if p >= 60) && c.ex_done == 0 && c.has_exercises() {
            Some(("ex-start", urls.exercises(c), 20, 65, 72, c.quiz_best.unwrap_or(0), 0))
        } else if c.ex_done > 0 && c.ex_done < c.ex_total && c.has_exercises() {
            Some(("ex-continue", urls.exercises(c), 20, 60, 48, c.ex_done, c.ex_total))
        } else {
            None
        };
        if let Some((kind, url, h, prio, cool, a, b)) = step {
            push(kind, Some(c), url, after_night(c, h), prio, cool, a, b);
            current_target.get_or_insert(c);
            break;
        }
    }

    // 3. Chapitre suivant dans l'ordre du programme (ou tout premier pas).
    let next = chapters.iter().find(|c| !c.started() && !c.rev_path.is_empty());
    if let Some(c) = next {
        if last_study == 0 {
            push("first", Some(c), urls.revision(c), now + 20 * HOUR_MS, 45, 72, 0, 0);
        } else {
            push("next", Some(c), urls.revision(c), last_study.max(now.saturating_sub(DAY_MS)) + 20 * HOUR_MS, 50, 72, 0, 0);
        }
    }

    // 4. Reprise après quelques jours d'absence : prioritaire dès qu'elle est mûre.
    if last_study > 0
        && let Some(c) = current_target.or(recent.first().copied()).or(next) {
            let url = if current_target.is_some() { urls.revision(c) } else { urls.home() };
            push("comeback", Some(c), url, last_study + 3 * DAY_MS, 95, 96, 0, 0);
        }

    // 5. Saison d'examen : un sujet d'annale par semaine, au plus.
    if exam_season && last_study > 0 {
        push("exam", None, urls.home(), now + 20 * HOUR_MS, 55, 168, 0, 0);
    }

    out.sort_by(|x, y| {
        let p = |v: &Value| v["priority"].as_u64().unwrap_or(0);
        p(y).cmp(&p(x))
    });
    json!({ "ok": true, "lastStudyAt": last_study, "candidates": out })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_780_000_000_000;

    fn ch(id: &str, extra: Value) -> Value {
        let mut base = json!({
            "id": id, "title": format!("Chapitre {id}"), "revPath": format!("data/c/{id}/rev.json"),
            "quizPath": format!("data/c/{id}/quiz.json"), "revPct": 0, "exDone": 0, "exTotal": 4,
            "status": "nouveau", "dueAt": 0, "lastAt": 0
        });
        for (k, v) in extra.as_object().unwrap() {
            base[k] = v.clone();
        }
        base
    }

    fn run(chapters: Vec<Value>) -> Vec<Value> {
        let res = plan(&json!({ "lang": "fr", "now": NOW, "classId": "c", "chapters": chapters }));
        res["candidates"].as_array().unwrap().clone()
    }

    fn kinds(c: &[Value]) -> Vec<String> {
        c.iter().map(|v| v["kind"].as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn un_rappel_ne_parle_pas_de_fiche_quand_le_cours_est_une_lecon_animee() {
        for lang in ["fr", "ar"] {
            for kind in ["fragile", "due", "comeback", "sheet", "quiz-first", "quiz-retry", "ex-start", "ex-continue", "next", "first"] {
                let (titre, corps) = text(kind, lang == "ar", "T", 20, 4);
                let dit = |s: String| LECON_ANIMEE.iter().fold(s, |s, (f, l)| s.replace(f, l));
                let d = format!("{} {}", dit(titre), dit(corps));
                assert!(!d.contains("iche") && !d.contains("relire »") && !d.contains("الملخص"), "{lang} {kind} : {d}");
            }
        }
        let c = run(vec![ch("a", json!({ "revPath": "data/c/a/animations/l.json", "revPct": 20, "lastAt": NOW - 30 * HOUR_MS }))]);
        let s = c.iter().find(|v| v["kind"] == "sheet").expect("leçon en cours");
        assert_eq!(s["url"], "#/eleve/c/animation/a/data/c/a/animations/l.json");
        assert_eq!(s["title"], "Ta leçon « Chapitre a » t’attend");
    }

    #[test]
    fn brand_new_student_gets_a_first_step_tomorrow() {
        let c = run(vec![ch("a", json!({})), ch("b", json!({}))]);
        assert_eq!(kinds(&c), vec!["first"]);
        assert!(c[0]["title"].as_str().unwrap().contains("Chapitre a"));
        assert_eq!(c[0]["notBefore"].as_u64().unwrap(), NOW + 20 * HOUR_MS);
        assert_eq!(c[0]["url"], "#/eleve/c/revision/a/data/c/a/rev.json");
    }

    #[test]
    fn read_sheet_leads_to_quiz_after_a_night_not_rereading() {
        let c = run(vec![ch("a", json!({ "revPct": 90, "lastAt": NOW - HOUR_MS })), ch("b", json!({}))]);
        let k = kinds(&c);
        assert_eq!(k[0], "comeback");
        assert!(k.contains(&"quiz-first".to_string()));
        assert!(k.contains(&"next".to_string()));
        let q = c.iter().find(|v| v["kind"] == "quiz-first").unwrap();
        assert_eq!(q["notBefore"].as_u64().unwrap(), NOW - HOUR_MS + 16 * HOUR_MS);
        assert!(q["url"].as_str().unwrap().contains("/quiz/a/"));
        let back = c.iter().find(|v| v["kind"] == "comeback").unwrap();
        assert_eq!(back["notBefore"].as_u64().unwrap(), NOW - HOUR_MS + 3 * DAY_MS);
    }

    #[test]
    fn one_action_for_the_current_chapter_only() {
        let c = run(vec![
            ch("a", json!({ "revPct": 40, "lastAt": NOW - 3 * HOUR_MS })),
            ch("b", json!({ "revPct": 50, "lastAt": NOW - 30 * DAY_MS })),
        ]);
        let sheets: Vec<_> = c.iter().filter(|v| v["kind"] == "sheet").collect();
        assert_eq!(sheets.len(), 1);
        assert!(sheets[0]["body"].as_str().unwrap().contains("40 %"));
        assert!(sheets[0]["id"].as_str().unwrap().ends_with(":a"));
    }

    #[test]
    fn failed_quiz_suggests_a_second_attempt_and_success_leads_to_exercises() {
        let low = run(vec![ch("a", json!({ "revPct": 100, "quizBest": 40, "lastAt": NOW }))]);
        assert!(kinds(&low).contains(&"quiz-retry".to_string()));
        let ok = run(vec![ch("a", json!({ "revPct": 100, "quizBest": 80, "lastAt": NOW }))]);
        let ex = ok.iter().find(|v| v["kind"] == "ex-start").unwrap();
        assert!(ex["body"].as_str().unwrap().contains("80 %"));
        assert_eq!(ex["url"], "#/eleve/c/exercices/a");
        let more = run(vec![ch("a", json!({ "revPct": 100, "quizBest": 80, "exDone": 1, "lastAt": NOW }))]);
        let e = more.iter().find(|v| v["kind"] == "ex-continue").unwrap();
        assert!(e["body"].as_str().unwrap().starts_with("1 exercice validé sur 4"));
    }

    #[test]
    fn spaced_review_is_scheduled_at_the_due_date() {
        let due = NOW + 5 * DAY_MS;
        let c = run(vec![ch("a", json!({ "revPct": 100, "quizBest": 90, "exDone": 4, "status": "a-consolider", "dueAt": due, "lastAt": NOW - DAY_MS }))]);
        let d = c.iter().find(|v| v["kind"] == "due").unwrap();
        assert_eq!(d["notBefore"].as_u64().unwrap(), due);
        assert!(d["title"].as_str().unwrap().contains("s’effacer"));
        let fr = run(vec![ch("a", json!({ "revPct": 100, "quizBest": 30, "status": "fragile", "lastAt": NOW }))]);
        let f = fr.iter().find(|v| v["kind"] == "fragile").unwrap();
        assert!(f["url"].as_str().unwrap().contains("/revision/a/"));
        assert_eq!(f["notBefore"].as_u64().unwrap(), NOW + 18 * HOUR_MS);
    }

    #[test]
    fn a_half_read_sheet_is_finished_before_being_reviewed() {
        let c = run(vec![ch("a", json!({ "revPct": 45, "status": "a-revoir", "dueAt": NOW - DAY_MS, "lastAt": NOW - 2 * DAY_MS }))]);
        assert!(!kinds(&c).contains(&"due".to_string()));
        assert!(kinds(&c).contains(&"sheet".to_string()));
    }

    #[test]
    fn locked_chapters_are_never_suggested_and_long_titles_are_shortened() {
        let c = run(vec![
            ch("a", json!({ "allowed": false })),
            ch("b", json!({ "title": "Les fonctions logarithmiques et exponentielles : étude complète" })),
        ]);
        assert_eq!(c.len(), 1);
        let t = c[0]["title"].as_str().unwrap();
        assert!(t.contains("…"), "{t}");
        assert!(!t.contains("Chapitre a"));
    }

    #[test]
    fn arabic_texts_and_exam_season() {
        let res = plan(&json!({ "lang": "ar", "now": NOW, "classId": "c", "examSeason": true,
            "chapters": [ch("a", json!({ "revPct": 30, "lastAt": NOW }))] }));
        let c = res["candidates"].as_array().unwrap();
        assert!(c.iter().any(|v| v["kind"] == "exam"));
        assert!(c.iter().find(|v| v["kind"] == "sheet").unwrap()["body"].as_str().unwrap().contains("30٪"));
    }
}
