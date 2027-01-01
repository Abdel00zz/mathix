//! Actions typées pour tous les événements UI (élève, admin, studio) et attributs `data-action`.
//!
//! Toute faute de frappe sur un nom d'action devient une erreur de compilation :
//! - Les vues émettent les attributs uniquement via [`data_action`] / [`action_selector`].
//! - Les événements entrants sont décodés en un seul point via [`Action::parse`].
//! - Les actions d'administration et de Studio restent strictement isolées derrière `#[cfg(feature = "admin")]`.

/// Ensemble exhaustif des actions UI reconnues par le moteur frontend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    // === Global shell, navigation, langue, thème, compte élève ===
    RetryLoad,
    SbToggle,
    SbTheme,
    ToggleTheme,
    ToggleLang,
    SetLang,
    SetTheme,
    SetClass,
    SbOrient,
    SbHelp,
    OpenSettings,
    LoginChangePhone,
    GoLogin,
    RequireAccount,
    StudentPhoneSubmit,
    StudentGoogleLogin,
    StudentLogout,
    StudentContinueGuest,
    SetPalette,
    ToggleSound,
    ToggleFree,
    SettingsSave,
    ExportBackup,
    ResetProgress,
    CloudSync,
    Keydown,

    // === Modales, orientation, lightbox ===
    ModalClose,
    ModalClosed,
    OrientTab,
    OrientMode,
    MediaZoom,
    LightboxClose,

    // === Sélecteur de classe, tableau de bord, cadre référentiel ===
    RoleFilter,
    PickClass,
    DashTab,
    DashToggleChapter,
    ProbView,
    ExamFilter,
    ExamOpen,
    OlyScope,
    OlyYear,
    OlySort,
    OlyReset,
    ConcSchool,
    ConcKind,
    CadreDomain,
    CadreStatus,
    CadreReset,
    CadreToggle,

    // === Fiches de révision & mode Focus ===
    RevJump,
    RevTheme,
    RevZoom,
    RevSeyes,
    RevToggleAll,
    RevToggleBlanks,
    RevPrint,
    RevMarkDone,
    RevToggleBlock,
    RevSyncDom,
    /// La leçon animée ouverte dit où en est l'élève.
    LessonProgress,
    FocusNavBlock,
    FocusPrev,
    FocusNext,
    FocusGoto,
    FocusToggleMode,
    FocusClose,
    FocusClosed,
    ToggleBlank,
    CheckBlank,
    BlankChoices,

    // === Exercices, examens & impression ===
    ExoPrint,
    PrintOpt,
    PrintPreset,
    PrintTogglePv,
    PrintNav,
    PrintClose,
    PrintClosed,
    PrintConfirm,
    ExoZoom,
    ExoPaper,
    ExoPoints,
    ExoToggleAllHints,
    ExoToggleHint,
    ExoOpenEval,
    EvalSave,

    // === Quiz & Concours ===
    QuizPick,
    QuizInput,
    QuizMove,
    QuizSubmit,
    QuizPrev,
    QuizSkip,
    QuizNext,
    QuizHint,
    QuizRetry,
    QuizRetryWrong,

    // === Console Admin (isolée derrière `--features admin`) ===
    #[cfg(feature = "admin")]
    AdminLogin,
    #[cfg(feature = "admin")]
    AdminLogout,
    #[cfg(feature = "admin")]
    AdminRefreshSession,
    #[cfg(feature = "admin")]
    AdminTab,
    #[cfg(feature = "admin")]
    AdminPilotClass,
    #[cfg(feature = "admin")]
    AdminPilotChapter,
    #[cfg(feature = "admin")]
    AdminPilotRefreshSensors,
    #[cfg(feature = "admin")]
    AdminPilotSave,
    #[cfg(feature = "admin")]
    AdminPilotRemove,
    #[cfg(feature = "admin")]
    AdminToggleSb,
    #[cfg(feature = "admin")]
    AdminToggleDrawer,
    #[cfg(feature = "admin")]
    AdminCloseDrawer,
    #[cfg(feature = "admin")]
    AdminTheme,
    #[cfg(feature = "admin")]
    AdminOpenClass,
    #[cfg(feature = "admin")]
    AdminTreeClass,
    #[cfg(feature = "admin")]
    AdminTreeCh,
    #[cfg(feature = "admin")]
    AdminTreeSearch,
    #[cfg(feature = "admin")]
    AdminRunAudit,
    #[cfg(feature = "admin")]
    AdminOvDel,
    #[cfg(feature = "admin")]
    AdminOvClear,
    #[cfg(feature = "admin")]
    AdminUsersSearch,
    #[cfg(feature = "admin")]
    AdminUsersRole,
    #[cfg(feature = "admin")]
    AdminUsersClass,
    #[cfg(feature = "admin")]
    AdminUsersSort,
    #[cfg(feature = "admin")]
    AdminUserStatus,
    #[cfg(feature = "admin")]
    AdminOpenUserConfig,
    #[cfg(feature = "admin")]
    AdminUserConfigSave,
    #[cfg(feature = "admin")]
    AdminUserSetPassword,
    #[cfg(feature = "admin")]
    AdminOpenPortfolio,
    #[cfg(feature = "admin")]
    AdminPfRefresh,
    #[cfg(feature = "admin")]
    AdminPfTab,
    #[cfg(feature = "admin")]
    AdminPfCh,
    #[cfg(feature = "admin")]
    AdminPfCopyReport,
    #[cfg(feature = "admin")]
    AdminPfNotify,
    #[cfg(feature = "admin")]
    AdminUserDel,
    #[cfg(feature = "admin")]
    AdminAddUserModal,
    #[cfg(feature = "admin")]
    AdminAddUserSubmit,
    #[cfg(feature = "admin")]
    #[cfg(feature = "admin")]
    AdminNotifSubtab,
    #[cfg(feature = "admin")]
    AdminNotifClearTarget,
    #[cfg(feature = "admin")]
    AdminNotifReuse,
    #[cfg(feature = "admin")]
    AdminSendNotif,
    #[cfg(feature = "admin")]
    AdminClearNotif,
    #[cfg(feature = "admin")]
    AdminUnlockCh,
    #[cfg(feature = "admin")]
    AdminJournalFilter,

    // === Studio éditorial (isolé derrière `--features admin`) ===
    #[cfg(feature = "admin")]
    StudioClass,
    #[cfg(feature = "admin")]
    StudioFilter,
    #[cfg(feature = "admin")]
    StudioToggleRail,
    #[cfg(feature = "admin")]
    StudioToggleCh,
    #[cfg(feature = "admin")]
    StudioOpen,
    #[cfg(feature = "admin")]
    StudioMode,
    #[cfg(feature = "admin")]
    StudioJsonInput,
    #[cfg(feature = "admin")]
    StudioDocSearch,
    #[cfg(feature = "admin")]
    StudioJumpSec,
    #[cfg(feature = "admin")]
    StudioUndo,
    #[cfg(feature = "admin")]
    StudioRedo,
    #[cfg(feature = "admin")]
    StudioLatexFmt,
    #[cfg(feature = "admin")]
    StudioAddBlkTypePick,
    #[cfg(feature = "admin")]
    StudioAddQuizTypePick,
    #[cfg(feature = "admin")]
    StudioRevTitle,
    #[cfg(feature = "admin")]
    StudioRevTitleAr,
    #[cfg(feature = "admin")]
    StudioRevSub,
    #[cfg(feature = "admin")]
    StudioRevCtx,
    #[cfg(feature = "admin")]
    StudioRevSecTitle,
    #[cfg(feature = "admin")]
    StudioRevSecTitleAr,
    #[cfg(feature = "admin")]
    StudioRevBlkTitle,
    #[cfg(feature = "admin")]
    StudioRevBlkContent,
    #[cfg(feature = "admin")]
    StudioRevBlkType,
    #[cfg(feature = "admin")]
    StudioRevBlkMove,
    #[cfg(feature = "admin")]
    StudioRevBlkInsert,
    #[cfg(feature = "admin")]
    StudioRevBlkAdd,
    #[cfg(feature = "admin")]
    StudioRevBlkDel,
    #[cfg(feature = "admin")]
    StudioRevBlkAddItem,
    #[cfg(feature = "admin")]
    StudioRevSecAdd,
    #[cfg(feature = "admin")]
    StudioRevSecMove,
    #[cfg(feature = "admin")]
    StudioRevSecDel,
    #[cfg(feature = "admin")]
    StudioQuizTitle,
    #[cfg(feature = "admin")]
    StudioQuizPrompt,
    #[cfg(feature = "admin")]
    StudioQuizExp,
    #[cfg(feature = "admin")]
    StudioQuizHint,
    #[cfg(feature = "admin")]
    StudioQuizOptText,
    #[cfg(feature = "admin")]
    StudioQuizOptCorrect,
    #[cfg(feature = "admin")]
    StudioQuizBool,
    #[cfg(feature = "admin")]
    StudioQuizAnswer,
    #[cfg(feature = "admin")]
    StudioQuizAdd,
    #[cfg(feature = "admin")]
    StudioQuizType,
    #[cfg(feature = "admin")]
    StudioQuizMove,
    #[cfg(feature = "admin")]
    StudioQuizDel,
    #[cfg(feature = "admin")]
    StudioQuizOptAdd,
    #[cfg(feature = "admin")]
    StudioQuizOptDel,
    #[cfg(feature = "admin")]
    StudioExoTopic,
    #[cfg(feature = "admin")]
    StudioExoDiff,
    #[cfg(feature = "admin")]
    StudioExoCtx,
    #[cfg(feature = "admin")]
    StudioExoQContent,
    #[cfg(feature = "admin")]
    StudioExoQHint,
    #[cfg(feature = "admin")]
    #[cfg(feature = "admin")]
    StudioExoSqContent,
    #[cfg(feature = "admin")]
    StudioExoSqHint,
    #[cfg(feature = "admin")]
    #[cfg(feature = "admin")]
    StudioExoSqBareme,
    #[cfg(feature = "admin")]
    StudioExoQAdd,
    #[cfg(feature = "admin")]
    StudioExoQMove,
    #[cfg(feature = "admin")]
    StudioExoQDel,
    #[cfg(feature = "admin")]
    StudioExoSqAdd,
    #[cfg(feature = "admin")]
    StudioExoSqDel,
    #[cfg(feature = "admin")]
    StudioOpenMediaEditor,
    #[cfg(feature = "admin")]
    StudioBlkMediaToggleGal,
    #[cfg(feature = "admin")]
    StudioBlkMediaPick,
    #[cfg(feature = "admin")]
    StudioBlkMediaAddUrl,
    #[cfg(feature = "admin")]
    StudioBlkMediaField,
    /// Pose une figure TikZ (code ou fichier du chapitre) dans la liste des médias.
    #[cfg(feature = "admin")]
    StudioBlkMediaTikz,
    #[cfg(feature = "admin")]
    StudioBlkMediaMove,
    #[cfg(feature = "admin")]
    StudioBlkMediaDel,
    #[cfg(feature = "admin")]
    StudioBlkMediaSave,
    #[cfg(feature = "admin")]
    StudioNewChapterModal,
    #[cfg(feature = "admin")]
    StudioChCreate,
    #[cfg(feature = "admin")]
    StudioNewProbModal,
    #[cfg(feature = "admin")]
    StudioProbCreate,
    #[cfg(feature = "admin")]
    StudioOpenResManager,
    #[cfg(feature = "admin")]
    StudioResTab,
    #[cfg(feature = "admin")]
    StudioChRename,
    #[cfg(feature = "admin")]
    StudioChDelete,
    #[cfg(feature = "admin")]
    StudioResOpen,
    #[cfg(feature = "admin")]
    StudioResCreate,
    #[cfg(feature = "admin")]
    StudioResMove,
    #[cfg(feature = "admin")]
    StudioResDelete,
    #[cfg(feature = "admin")]
    StudioImportTogglePaste,
    #[cfg(feature = "admin")]
    StudioImportPasteInput,
    #[cfg(feature = "admin")]
    StudioImportAnalyze,
    #[cfg(feature = "admin")]
    StudioImportCommit,
    #[cfg(feature = "admin")]
    StudioHistoryModal,
    #[cfg(feature = "admin")]
    StudioHistoryLoad,
    #[cfg(feature = "admin")]
    StudioMediaModal,
    #[cfg(feature = "admin")]
    StudioMediaUpload,
    #[cfg(feature = "admin")]
    StudioMediaDelete,
    #[cfg(feature = "admin")]
    StudioCopyMedia,
    #[cfg(feature = "admin")]
    StudioFormat,
    #[cfg(feature = "admin")]
    StudioDownload,
    #[cfg(feature = "admin")]
    StudioRevert,
    #[cfg(feature = "admin")]
    StudioPublish,
    #[cfg(feature = "admin")]
    StudioPrint,
    /// Fiche express : écrit un champ (`data-ptr` pointeur JSON, `data-fmt` format de saisie).
    #[cfg(feature = "admin")]
    StudioXpSet,
    /// Fiche express : agit sur une liste (`data-op` add|ins|del|up|down, `data-idx`, `data-tpl`).
    #[cfg(feature = "admin")]
    StudioXpArr,
}

impl Action {
    /// Nom canonique côté DOM (`data-action="..."`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RetryLoad => "retry-load",
            Self::SbToggle => "sb-toggle",
            Self::SbTheme => "sb-theme",
            Self::ToggleTheme => "toggle-theme",
            Self::ToggleLang => "toggle-lang",
            Self::SetLang => "set-lang",
            Self::SetTheme => "set-theme",
            Self::SetClass => "set-class",
            Self::SbOrient => "sb-orient",
            Self::SbHelp => "sb-help",
            Self::OpenSettings => "open-settings",
            Self::LoginChangePhone => "login-change-phone",
            Self::GoLogin => "go-login",
            Self::RequireAccount => "require-account",
            Self::StudentPhoneSubmit => "student-phone-submit",
            Self::StudentGoogleLogin => "student-google-login",
            Self::StudentLogout => "student-logout",
            Self::StudentContinueGuest => "student-continue-guest",
            Self::SetPalette => "set-palette",
            Self::ToggleSound => "toggle-sound",
            Self::ToggleFree => "toggle-free",
            Self::SettingsSave => "settings-save",
            Self::ExportBackup => "export-backup",
            Self::ResetProgress => "reset-progress",
            Self::CloudSync => "cloud-sync",
            Self::Keydown => "keydown",

            Self::ModalClose => "modal-close",
            Self::ModalClosed => "modal-closed",
            Self::OrientTab => "orient-tab",
            Self::OrientMode => "orient-mode",
            Self::MediaZoom => "media-zoom",
            Self::LightboxClose => "lightbox-close",

            Self::RoleFilter => "role-filter",
            Self::PickClass => "pick-class",
            Self::DashTab => "dash-tab",
            Self::DashToggleChapter => "dash-toggle-chapter",
            Self::ProbView => "prob-view",
            Self::ExamFilter => "exam-filter",
            Self::ExamOpen => "exam-open",
            Self::OlyScope => "oly-scope",
            Self::OlyYear => "oly-year",
            Self::OlySort => "oly-sort",
            Self::OlyReset => "oly-reset",
            Self::ConcSchool => "conc-school",
            Self::ConcKind => "conc-kind",
            Self::CadreDomain => "cadre-domain",
            Self::CadreStatus => "cadre-status",
            Self::CadreReset => "cadre-reset",
            Self::CadreToggle => "cadre-toggle",

            Self::RevJump => "rev-jump",
            Self::RevTheme => "rev-theme",
            Self::RevZoom => "rev-zoom",
            Self::RevSeyes => "rev-seyes",
            Self::RevToggleAll => "rev-toggle-all",
            Self::RevToggleBlanks => "rev-toggle-blanks",
            Self::RevPrint => "rev-print",
            Self::RevMarkDone => "rev-mark-done",
            Self::RevToggleBlock => "rev-toggle-block",
            Self::RevSyncDom => "rev-sync-dom",
            Self::LessonProgress => "lesson-progress",
            Self::FocusNavBlock => "focus-nav-block",
            Self::FocusPrev => "focus-prev",
            Self::FocusNext => "focus-next",
            Self::FocusGoto => "focus-goto",
            Self::FocusToggleMode => "focus-toggle-mode",
            Self::FocusClose => "focus-close",
            Self::FocusClosed => "focus-closed",
            Self::ToggleBlank => "toggle-blank",
            Self::CheckBlank => "check-blank",
            Self::BlankChoices => "blank-choices",

            Self::ExoPrint => "exo-print",
            Self::PrintOpt => "print-opt",
            Self::PrintPreset => "print-preset",
            Self::PrintTogglePv => "print-toggle-pv",
            Self::PrintNav => "print-nav",
            Self::PrintClose => "print-close",
            Self::PrintClosed => "print-closed",
            Self::PrintConfirm => "print-confirm",
            Self::ExoZoom => "exo-zoom",
            Self::ExoPaper => "exo-paper",
            Self::ExoPoints => "exo-points",
            Self::ExoToggleAllHints => "exo-toggle-all-hints",
            Self::ExoToggleHint => "exo-toggle-hint",
            Self::ExoOpenEval => "exo-open-eval",
            Self::EvalSave => "eval-save",

            Self::QuizPick => "quiz-pick",
            Self::QuizInput => "quiz-input",
            Self::QuizMove => "quiz-move",
            Self::QuizSubmit => "quiz-submit",
            Self::QuizPrev => "quiz-prev",
            Self::QuizSkip => "quiz-skip",
            Self::QuizNext => "quiz-next",
            Self::QuizHint => "quiz-hint",
            Self::QuizRetry => "quiz-retry",
            Self::QuizRetryWrong => "quiz-retry-wrong",

            #[cfg(feature = "admin")]
            Self::AdminLogin => "admin-login",
            #[cfg(feature = "admin")]
            Self::AdminLogout => "admin-logout",
            #[cfg(feature = "admin")]
            Self::AdminRefreshSession => "admin-refresh-session",
            #[cfg(feature = "admin")]
            Self::AdminTab => "admin-tab",
            #[cfg(feature = "admin")]
            Self::AdminPilotClass => "admin-pilot-class",
            #[cfg(feature = "admin")]
            Self::AdminPilotChapter => "admin-pilot-chapter",
            #[cfg(feature = "admin")]
            Self::AdminPilotRefreshSensors => "admin-pilot-refresh-sensors",
            #[cfg(feature = "admin")]
            Self::AdminPilotSave => "admin-pilot-save",
            #[cfg(feature = "admin")]
            Self::AdminPilotRemove => "admin-pilot-remove",
            #[cfg(feature = "admin")]
            Self::AdminToggleSb => "admin-toggle-sb",
            #[cfg(feature = "admin")]
            Self::AdminToggleDrawer => "admin-toggle-drawer",
            #[cfg(feature = "admin")]
            Self::AdminCloseDrawer => "admin-close-drawer",
            #[cfg(feature = "admin")]
            Self::AdminTheme => "admin-theme",
            #[cfg(feature = "admin")]
            Self::AdminOpenClass => "admin-open-class",
            #[cfg(feature = "admin")]
            Self::AdminTreeClass => "admin-tree-class",
            #[cfg(feature = "admin")]
            Self::AdminTreeCh => "admin-tree-ch",
            #[cfg(feature = "admin")]
            Self::AdminTreeSearch => "admin-tree-search",
            #[cfg(feature = "admin")]
            Self::AdminRunAudit => "admin-run-audit",
            #[cfg(feature = "admin")]
            Self::AdminOvDel => "admin-ov-del",
            #[cfg(feature = "admin")]
            Self::AdminOvClear => "admin-ov-clear",
            #[cfg(feature = "admin")]
            Self::AdminUsersSearch => "admin-users-search",
            #[cfg(feature = "admin")]
            Self::AdminUsersRole => "admin-users-role",
            #[cfg(feature = "admin")]
            Self::AdminUsersClass => "admin-users-class",
            #[cfg(feature = "admin")]
            Self::AdminUsersSort => "admin-users-sort",
            #[cfg(feature = "admin")]
            Self::AdminUserStatus => "admin-user-status",
            #[cfg(feature = "admin")]
            Self::AdminOpenUserConfig => "admin-open-user-config",
            #[cfg(feature = "admin")]
            Self::AdminUserConfigSave => "admin-user-config-save",
            #[cfg(feature = "admin")]
            Self::AdminUserSetPassword => "admin-user-set-password",
            #[cfg(feature = "admin")]
            Self::AdminOpenPortfolio => "admin-open-portfolio",
            #[cfg(feature = "admin")]
            Self::AdminPfRefresh => "admin-pf-refresh",
            #[cfg(feature = "admin")]
            Self::AdminPfTab => "admin-pf-tab",
            #[cfg(feature = "admin")]
            Self::AdminPfCh => "admin-pf-ch",
            #[cfg(feature = "admin")]
            Self::AdminPfCopyReport => "admin-pf-copy-report",
            #[cfg(feature = "admin")]
            Self::AdminPfNotify => "admin-pf-notify",
            #[cfg(feature = "admin")]
            Self::AdminUserDel => "admin-user-del",
            #[cfg(feature = "admin")]
            Self::AdminAddUserModal => "admin-add-user-modal",
            #[cfg(feature = "admin")]
            Self::AdminAddUserSubmit => "admin-add-user-submit",
            #[cfg(feature = "admin")]
            #[cfg(feature = "admin")]
            Self::AdminNotifSubtab => "admin-notif-subtab",
            #[cfg(feature = "admin")]
            Self::AdminNotifClearTarget => "admin-notif-clear-target",
            #[cfg(feature = "admin")]
            Self::AdminNotifReuse => "admin-notif-reuse",
            #[cfg(feature = "admin")]
            Self::AdminSendNotif => "admin-send-notif",
            #[cfg(feature = "admin")]
            Self::AdminClearNotif => "admin-clear-notif",
            #[cfg(feature = "admin")]
            Self::AdminUnlockCh => "admin-unlock-ch",
            #[cfg(feature = "admin")]
            Self::AdminJournalFilter => "admin-journal-filter",

            #[cfg(feature = "admin")]
            Self::StudioClass => "studio-class",
            #[cfg(feature = "admin")]
            Self::StudioFilter => "studio-filter",
            #[cfg(feature = "admin")]
            Self::StudioToggleRail => "studio-toggle-rail",
            #[cfg(feature = "admin")]
            Self::StudioToggleCh => "studio-toggle-ch",
            #[cfg(feature = "admin")]
            Self::StudioOpen => "studio-open",
            #[cfg(feature = "admin")]
            Self::StudioMode => "studio-mode",
            #[cfg(feature = "admin")]
            Self::StudioJsonInput => "studio-json-input",
            #[cfg(feature = "admin")]
            Self::StudioDocSearch => "studio-doc-search",
            #[cfg(feature = "admin")]
            Self::StudioJumpSec => "studio-jump-sec",
            #[cfg(feature = "admin")]
            Self::StudioUndo => "studio-undo",
            #[cfg(feature = "admin")]
            Self::StudioRedo => "studio-redo",
            #[cfg(feature = "admin")]
            Self::StudioLatexFmt => "studio-latex-fmt",
            #[cfg(feature = "admin")]
            Self::StudioAddBlkTypePick => "studio-add-blk-type-pick",
            #[cfg(feature = "admin")]
            Self::StudioAddQuizTypePick => "studio-add-quiz-type-pick",
            #[cfg(feature = "admin")]
            Self::StudioRevTitle => "studio-rev-title",
            #[cfg(feature = "admin")]
            Self::StudioRevTitleAr => "studio-rev-title-ar",
            #[cfg(feature = "admin")]
            Self::StudioRevSub => "studio-rev-sub",
            #[cfg(feature = "admin")]
            Self::StudioRevCtx => "studio-rev-ctx",
            #[cfg(feature = "admin")]
            Self::StudioRevSecTitle => "studio-rev-sec-title",
            #[cfg(feature = "admin")]
            Self::StudioRevSecTitleAr => "studio-rev-sec-title-ar",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkTitle => "studio-rev-blk-title",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkContent => "studio-rev-blk-content",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkType => "studio-rev-blk-type",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkMove => "studio-rev-blk-move",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkInsert => "studio-rev-blk-insert",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkAdd => "studio-rev-blk-add",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkDel => "studio-rev-blk-del",
            #[cfg(feature = "admin")]
            Self::StudioRevBlkAddItem => "studio-rev-blk-add-item",
            #[cfg(feature = "admin")]
            Self::StudioRevSecAdd => "studio-rev-sec-add",
            #[cfg(feature = "admin")]
            Self::StudioRevSecMove => "studio-rev-sec-move",
            #[cfg(feature = "admin")]
            Self::StudioRevSecDel => "studio-rev-sec-del",
            #[cfg(feature = "admin")]
            Self::StudioQuizTitle => "studio-quiz-title",
            #[cfg(feature = "admin")]
            Self::StudioQuizPrompt => "studio-quiz-prompt",
            #[cfg(feature = "admin")]
            Self::StudioQuizExp => "studio-quiz-exp",
            #[cfg(feature = "admin")]
            Self::StudioQuizHint => "studio-quiz-hint",
            #[cfg(feature = "admin")]
            Self::StudioQuizOptText => "studio-quiz-opt-text",
            #[cfg(feature = "admin")]
            Self::StudioQuizOptCorrect => "studio-quiz-opt-correct",
            #[cfg(feature = "admin")]
            Self::StudioQuizBool => "studio-quiz-bool",
            #[cfg(feature = "admin")]
            Self::StudioQuizAnswer => "studio-quiz-answer",
            #[cfg(feature = "admin")]
            Self::StudioQuizAdd => "studio-quiz-add",
            #[cfg(feature = "admin")]
            Self::StudioQuizType => "studio-quiz-type",
            #[cfg(feature = "admin")]
            Self::StudioQuizMove => "studio-quiz-move",
            #[cfg(feature = "admin")]
            Self::StudioQuizDel => "studio-quiz-del",
            #[cfg(feature = "admin")]
            Self::StudioQuizOptAdd => "studio-quiz-opt-add",
            #[cfg(feature = "admin")]
            Self::StudioQuizOptDel => "studio-quiz-opt-del",
            #[cfg(feature = "admin")]
            Self::StudioExoTopic => "studio-exo-topic",
            #[cfg(feature = "admin")]
            Self::StudioExoDiff => "studio-exo-diff",
            #[cfg(feature = "admin")]
            Self::StudioExoCtx => "studio-exo-ctx",
            #[cfg(feature = "admin")]
            Self::StudioExoQContent => "studio-exo-q-content",
            #[cfg(feature = "admin")]
            Self::StudioExoQHint => "studio-exo-q-hint",
            #[cfg(feature = "admin")]
            #[cfg(feature = "admin")]
            Self::StudioExoSqContent => "studio-exo-sq-content",
            #[cfg(feature = "admin")]
            Self::StudioExoSqHint => "studio-exo-sq-hint",
            #[cfg(feature = "admin")]
            #[cfg(feature = "admin")]
            Self::StudioExoSqBareme => "studio-exo-sq-bareme",
            #[cfg(feature = "admin")]
            Self::StudioExoQAdd => "studio-exo-q-add",
            #[cfg(feature = "admin")]
            Self::StudioExoQMove => "studio-exo-q-move",
            #[cfg(feature = "admin")]
            Self::StudioExoQDel => "studio-exo-q-del",
            #[cfg(feature = "admin")]
            Self::StudioExoSqAdd => "studio-exo-sq-add",
            #[cfg(feature = "admin")]
            Self::StudioExoSqDel => "studio-exo-sq-del",
            #[cfg(feature = "admin")]
            Self::StudioOpenMediaEditor => "studio-open-media-editor",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaToggleGal => "studio-blk-media-toggle-gal",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaPick => "studio-blk-media-pick",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaAddUrl => "studio-blk-media-add-url",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaField => "studio-blk-media-field",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaTikz => "studio-blk-media-tikz",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaMove => "studio-blk-media-move",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaDel => "studio-blk-media-del",
            #[cfg(feature = "admin")]
            Self::StudioBlkMediaSave => "studio-blk-media-save",
            #[cfg(feature = "admin")]
            Self::StudioNewChapterModal => "studio-new-chapter-modal",
            #[cfg(feature = "admin")]
            Self::StudioChCreate => "studio-ch-create",
            #[cfg(feature = "admin")]
            Self::StudioNewProbModal => "studio-new-prob-modal",
            #[cfg(feature = "admin")]
            Self::StudioProbCreate => "studio-prob-create",
            #[cfg(feature = "admin")]
            Self::StudioOpenResManager => "studio-open-res-manager",
            #[cfg(feature = "admin")]
            Self::StudioResTab => "studio-res-tab",
            #[cfg(feature = "admin")]
            Self::StudioChRename => "studio-ch-rename",
            #[cfg(feature = "admin")]
            Self::StudioChDelete => "studio-ch-delete",
            #[cfg(feature = "admin")]
            Self::StudioResOpen => "studio-res-open",
            #[cfg(feature = "admin")]
            Self::StudioResCreate => "studio-res-create",
            #[cfg(feature = "admin")]
            Self::StudioResMove => "studio-res-move",
            #[cfg(feature = "admin")]
            Self::StudioResDelete => "studio-res-delete",
            #[cfg(feature = "admin")]
            Self::StudioImportTogglePaste => "studio-import-toggle-paste",
            #[cfg(feature = "admin")]
            Self::StudioImportPasteInput => "studio-import-paste-input",
            #[cfg(feature = "admin")]
            Self::StudioImportAnalyze => "studio-import-analyze",
            #[cfg(feature = "admin")]
            Self::StudioImportCommit => "studio-import-commit",
            #[cfg(feature = "admin")]
            Self::StudioHistoryModal => "studio-history-modal",
            #[cfg(feature = "admin")]
            Self::StudioHistoryLoad => "studio-history-load",
            #[cfg(feature = "admin")]
            Self::StudioMediaModal => "studio-media-modal",
            #[cfg(feature = "admin")]
            Self::StudioMediaUpload => "studio-media-upload",
            #[cfg(feature = "admin")]
            Self::StudioMediaDelete => "studio-media-delete",
            #[cfg(feature = "admin")]
            Self::StudioCopyMedia => "studio-copy-media",
            #[cfg(feature = "admin")]
            Self::StudioFormat => "studio-format",
            #[cfg(feature = "admin")]
            Self::StudioDownload => "studio-download",
            #[cfg(feature = "admin")]
            Self::StudioRevert => "studio-revert",
            #[cfg(feature = "admin")]
            Self::StudioPublish => "studio-publish",
            #[cfg(feature = "admin")]
            Self::StudioPrint => "studio-print",
            #[cfg(feature = "admin")]
            Self::StudioXpSet => "studio-xp-set",
            #[cfg(feature = "admin")]
            Self::StudioXpArr => "studio-xp-arr",
        }
    }

    /// Unique parseur d'actions entrantes (DOM `data-action` ou événements hôte JS).
    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "retry-load" => Self::RetryLoad,
            "sb-toggle" => Self::SbToggle,
            "sb-theme" => Self::SbTheme,
            "toggle-theme" => Self::ToggleTheme,
            "toggle-lang" => Self::ToggleLang,
            "set-lang" => Self::SetLang,
            "set-theme" => Self::SetTheme,
            "set-class" => Self::SetClass,
            "sb-orient" => Self::SbOrient,
            "sb-help" => Self::SbHelp,
            "open-settings" => Self::OpenSettings,
            "login-change-phone" => Self::LoginChangePhone,
            "go-login" => Self::GoLogin,
            "require-account" => Self::RequireAccount,
            "student-phone-submit" => Self::StudentPhoneSubmit,
            "student-google-login" => Self::StudentGoogleLogin,
            "student-logout" => Self::StudentLogout,
            "student-continue-guest" => Self::StudentContinueGuest,
            "set-palette" => Self::SetPalette,
            "toggle-sound" => Self::ToggleSound,
            "toggle-free" => Self::ToggleFree,
            "settings-save" => Self::SettingsSave,
            "export-backup" => Self::ExportBackup,
            "reset-progress" => Self::ResetProgress,
            "cloud-sync" => Self::CloudSync,
            "keydown" => Self::Keydown,

            "modal-close" => Self::ModalClose,
            "modal-closed" => Self::ModalClosed,
            "orient-tab" => Self::OrientTab,
            "orient-mode" => Self::OrientMode,
            "media-zoom" => Self::MediaZoom,
            "lightbox-close" => Self::LightboxClose,

            "role-filter" => Self::RoleFilter,
            "pick-class" => Self::PickClass,
            "dash-tab" => Self::DashTab,
            "dash-toggle-chapter" => Self::DashToggleChapter,
            "prob-view" => Self::ProbView,
            "exam-filter" => Self::ExamFilter,
            "exam-open" => Self::ExamOpen,
            "oly-scope" => Self::OlyScope,
            "oly-year" => Self::OlyYear,
            "oly-sort" => Self::OlySort,
            "oly-reset" => Self::OlyReset,
            "conc-school" => Self::ConcSchool,
            "conc-kind" => Self::ConcKind,
            "cadre-domain" => Self::CadreDomain,
            "cadre-status" => Self::CadreStatus,
            "cadre-reset" => Self::CadreReset,
            "cadre-toggle" => Self::CadreToggle,

            "rev-jump" => Self::RevJump,
            "rev-theme" => Self::RevTheme,
            "rev-zoom" => Self::RevZoom,
            "rev-seyes" => Self::RevSeyes,
            "rev-toggle-all" => Self::RevToggleAll,
            "rev-toggle-blanks" => Self::RevToggleBlanks,
            "rev-print" => Self::RevPrint,
            "rev-mark-done" => Self::RevMarkDone,
            "rev-toggle-block" => Self::RevToggleBlock,
            "rev-sync-dom" => Self::RevSyncDom,
            "lesson-progress" => Self::LessonProgress,
            "focus-nav-block" => Self::FocusNavBlock,
            "focus-prev" => Self::FocusPrev,
            "focus-next" => Self::FocusNext,
            "focus-goto" => Self::FocusGoto,
            "focus-toggle-mode" => Self::FocusToggleMode,
            "focus-close" => Self::FocusClose,
            "focus-closed" => Self::FocusClosed,
            "toggle-blank" => Self::ToggleBlank,
            "check-blank" => Self::CheckBlank,
            "blank-choices" => Self::BlankChoices,

            "exo-print" => Self::ExoPrint,
            "print-opt" => Self::PrintOpt,
            "print-preset" => Self::PrintPreset,
            "print-toggle-pv" => Self::PrintTogglePv,
            "print-nav" => Self::PrintNav,
            "print-close" => Self::PrintClose,
            "print-closed" => Self::PrintClosed,
            "print-confirm" => Self::PrintConfirm,
            "exo-zoom" => Self::ExoZoom,
            "exo-paper" => Self::ExoPaper,
            "exo-points" => Self::ExoPoints,
            "exo-toggle-all-hints" => Self::ExoToggleAllHints,
            "exo-toggle-hint" => Self::ExoToggleHint,
            "exo-open-eval" => Self::ExoOpenEval,
            "eval-save" => Self::EvalSave,

            "quiz-pick" => Self::QuizPick,
            "quiz-input" => Self::QuizInput,
            "quiz-move" => Self::QuizMove,
            "quiz-submit" => Self::QuizSubmit,
            "quiz-prev" => Self::QuizPrev,
            "quiz-skip" => Self::QuizSkip,
            "quiz-next" => Self::QuizNext,
            "quiz-hint" => Self::QuizHint,
            "quiz-retry" => Self::QuizRetry,
            "quiz-retry-wrong" => Self::QuizRetryWrong,

            #[cfg(feature = "admin")]
            "admin-login" => Self::AdminLogin,
            #[cfg(feature = "admin")]
            "admin-logout" => Self::AdminLogout,
            #[cfg(feature = "admin")]
            "admin-refresh-session" => Self::AdminRefreshSession,
            #[cfg(feature = "admin")]
            "admin-tab" => Self::AdminTab,
            #[cfg(feature = "admin")]
            "admin-pilot-class" => Self::AdminPilotClass,
            #[cfg(feature = "admin")]
            "admin-pilot-chapter" => Self::AdminPilotChapter,
            #[cfg(feature = "admin")]
            "admin-pilot-refresh-sensors" => Self::AdminPilotRefreshSensors,
            #[cfg(feature = "admin")]
            "admin-pilot-save" => Self::AdminPilotSave,
            #[cfg(feature = "admin")]
            "admin-pilot-remove" => Self::AdminPilotRemove,
            #[cfg(feature = "admin")]
            "admin-toggle-sb" => Self::AdminToggleSb,
            #[cfg(feature = "admin")]
            "admin-toggle-drawer" => Self::AdminToggleDrawer,
            #[cfg(feature = "admin")]
            "admin-close-drawer" => Self::AdminCloseDrawer,
            #[cfg(feature = "admin")]
            "admin-theme" => Self::AdminTheme,
            #[cfg(feature = "admin")]
            "admin-open-class" => Self::AdminOpenClass,
            #[cfg(feature = "admin")]
            "admin-tree-class" => Self::AdminTreeClass,
            #[cfg(feature = "admin")]
            "admin-tree-ch" => Self::AdminTreeCh,
            #[cfg(feature = "admin")]
            "admin-tree-search" => Self::AdminTreeSearch,
            #[cfg(feature = "admin")]
            "admin-run-audit" => Self::AdminRunAudit,
            #[cfg(feature = "admin")]
            "admin-ov-del" => Self::AdminOvDel,
            #[cfg(feature = "admin")]
            "admin-ov-clear" => Self::AdminOvClear,
            #[cfg(feature = "admin")]
            "admin-users-search" => Self::AdminUsersSearch,
            #[cfg(feature = "admin")]
            "admin-users-role" => Self::AdminUsersRole,
            #[cfg(feature = "admin")]
            "admin-users-class" => Self::AdminUsersClass,
            #[cfg(feature = "admin")]
            "admin-users-sort" => Self::AdminUsersSort,
            #[cfg(feature = "admin")]
            "admin-user-status" => Self::AdminUserStatus,
            #[cfg(feature = "admin")]
            "admin-open-user-config" => Self::AdminOpenUserConfig,
            #[cfg(feature = "admin")]
            "admin-user-config-save" => Self::AdminUserConfigSave,
            #[cfg(feature = "admin")]
            "admin-user-set-password" => Self::AdminUserSetPassword,
            #[cfg(feature = "admin")]
            "admin-open-portfolio" => Self::AdminOpenPortfolio,
            #[cfg(feature = "admin")]
            "admin-pf-refresh" => Self::AdminPfRefresh,
            #[cfg(feature = "admin")]
            "admin-pf-tab" => Self::AdminPfTab,
            #[cfg(feature = "admin")]
            "admin-pf-ch" => Self::AdminPfCh,
            #[cfg(feature = "admin")]
            "admin-pf-copy-report" => Self::AdminPfCopyReport,
            #[cfg(feature = "admin")]
            "admin-pf-notify" => Self::AdminPfNotify,
            #[cfg(feature = "admin")]
            "admin-user-del" => Self::AdminUserDel,
            #[cfg(feature = "admin")]
            "admin-add-user-modal" => Self::AdminAddUserModal,
            #[cfg(feature = "admin")]
            "admin-add-user-submit" => Self::AdminAddUserSubmit,
            #[cfg(feature = "admin")]
            #[cfg(feature = "admin")]
            "admin-notif-subtab" => Self::AdminNotifSubtab,
            #[cfg(feature = "admin")]
            "admin-notif-clear-target" => Self::AdminNotifClearTarget,
            #[cfg(feature = "admin")]
            "admin-notif-reuse" => Self::AdminNotifReuse,
            #[cfg(feature = "admin")]
            "admin-send-notif" => Self::AdminSendNotif,
            #[cfg(feature = "admin")]
            "admin-clear-notif" => Self::AdminClearNotif,
            #[cfg(feature = "admin")]
            "admin-unlock-ch" => Self::AdminUnlockCh,
            #[cfg(feature = "admin")]
            "admin-journal-filter" => Self::AdminJournalFilter,

            #[cfg(feature = "admin")]
            "studio-class" => Self::StudioClass,
            #[cfg(feature = "admin")]
            "studio-filter" => Self::StudioFilter,
            #[cfg(feature = "admin")]
            "studio-toggle-rail" => Self::StudioToggleRail,
            #[cfg(feature = "admin")]
            "studio-toggle-ch" => Self::StudioToggleCh,
            #[cfg(feature = "admin")]
            "studio-open" => Self::StudioOpen,
            #[cfg(feature = "admin")]
            "studio-mode" => Self::StudioMode,
            #[cfg(feature = "admin")]
            "studio-json-input" => Self::StudioJsonInput,
            #[cfg(feature = "admin")]
            "studio-doc-search" => Self::StudioDocSearch,
            #[cfg(feature = "admin")]
            "studio-jump-sec" => Self::StudioJumpSec,
            #[cfg(feature = "admin")]
            "studio-undo" => Self::StudioUndo,
            #[cfg(feature = "admin")]
            "studio-redo" => Self::StudioRedo,
            #[cfg(feature = "admin")]
            "studio-latex-fmt" => Self::StudioLatexFmt,
            #[cfg(feature = "admin")]
            "studio-add-blk-type-pick" => Self::StudioAddBlkTypePick,
            #[cfg(feature = "admin")]
            "studio-add-quiz-type-pick" => Self::StudioAddQuizTypePick,
            #[cfg(feature = "admin")]
            "studio-rev-title" => Self::StudioRevTitle,
            #[cfg(feature = "admin")]
            "studio-rev-title-ar" => Self::StudioRevTitleAr,
            #[cfg(feature = "admin")]
            "studio-rev-sub" => Self::StudioRevSub,
            #[cfg(feature = "admin")]
            "studio-rev-ctx" => Self::StudioRevCtx,
            #[cfg(feature = "admin")]
            "studio-rev-sec-title" => Self::StudioRevSecTitle,
            #[cfg(feature = "admin")]
            "studio-rev-sec-title-ar" => Self::StudioRevSecTitleAr,
            #[cfg(feature = "admin")]
            "studio-rev-blk-title" => Self::StudioRevBlkTitle,
            #[cfg(feature = "admin")]
            "studio-rev-blk-content" => Self::StudioRevBlkContent,
            #[cfg(feature = "admin")]
            "studio-rev-blk-type" => Self::StudioRevBlkType,
            #[cfg(feature = "admin")]
            "studio-rev-blk-move" => Self::StudioRevBlkMove,
            #[cfg(feature = "admin")]
            "studio-rev-blk-insert" => Self::StudioRevBlkInsert,
            #[cfg(feature = "admin")]
            "studio-rev-blk-add" => Self::StudioRevBlkAdd,
            #[cfg(feature = "admin")]
            "studio-rev-blk-del" => Self::StudioRevBlkDel,
            #[cfg(feature = "admin")]
            "studio-rev-blk-add-item" => Self::StudioRevBlkAddItem,
            #[cfg(feature = "admin")]
            "studio-rev-sec-add" => Self::StudioRevSecAdd,
            #[cfg(feature = "admin")]
            "studio-rev-sec-move" => Self::StudioRevSecMove,
            #[cfg(feature = "admin")]
            "studio-rev-sec-del" => Self::StudioRevSecDel,
            #[cfg(feature = "admin")]
            "studio-quiz-title" => Self::StudioQuizTitle,
            #[cfg(feature = "admin")]
            "studio-quiz-prompt" => Self::StudioQuizPrompt,
            #[cfg(feature = "admin")]
            "studio-quiz-exp" => Self::StudioQuizExp,
            #[cfg(feature = "admin")]
            "studio-quiz-hint" => Self::StudioQuizHint,
            #[cfg(feature = "admin")]
            "studio-quiz-opt-text" => Self::StudioQuizOptText,
            #[cfg(feature = "admin")]
            "studio-quiz-opt-correct" => Self::StudioQuizOptCorrect,
            #[cfg(feature = "admin")]
            "studio-quiz-bool" => Self::StudioQuizBool,
            #[cfg(feature = "admin")]
            "studio-quiz-answer" => Self::StudioQuizAnswer,
            #[cfg(feature = "admin")]
            "studio-quiz-add" => Self::StudioQuizAdd,
            #[cfg(feature = "admin")]
            "studio-quiz-type" => Self::StudioQuizType,
            #[cfg(feature = "admin")]
            "studio-quiz-move" => Self::StudioQuizMove,
            #[cfg(feature = "admin")]
            "studio-quiz-del" => Self::StudioQuizDel,
            #[cfg(feature = "admin")]
            "studio-quiz-opt-add" => Self::StudioQuizOptAdd,
            #[cfg(feature = "admin")]
            "studio-quiz-opt-del" => Self::StudioQuizOptDel,
            #[cfg(feature = "admin")]
            "studio-exo-topic" => Self::StudioExoTopic,
            #[cfg(feature = "admin")]
            "studio-exo-diff" => Self::StudioExoDiff,
            #[cfg(feature = "admin")]
            "studio-exo-ctx" => Self::StudioExoCtx,
            #[cfg(feature = "admin")]
            "studio-exo-q-content" => Self::StudioExoQContent,
            #[cfg(feature = "admin")]
            "studio-exo-q-hint" => Self::StudioExoQHint,
            #[cfg(feature = "admin")]
            #[cfg(feature = "admin")]
            "studio-exo-sq-content" => Self::StudioExoSqContent,
            #[cfg(feature = "admin")]
            "studio-exo-sq-hint" => Self::StudioExoSqHint,
            #[cfg(feature = "admin")]
            #[cfg(feature = "admin")]
            "studio-exo-sq-bareme" => Self::StudioExoSqBareme,
            #[cfg(feature = "admin")]
            "studio-exo-q-add" => Self::StudioExoQAdd,
            #[cfg(feature = "admin")]
            "studio-exo-q-move" => Self::StudioExoQMove,
            #[cfg(feature = "admin")]
            "studio-exo-q-del" => Self::StudioExoQDel,
            #[cfg(feature = "admin")]
            "studio-exo-sq-add" => Self::StudioExoSqAdd,
            #[cfg(feature = "admin")]
            "studio-exo-sq-del" => Self::StudioExoSqDel,
            #[cfg(feature = "admin")]
            "studio-open-media-editor" => Self::StudioOpenMediaEditor,
            #[cfg(feature = "admin")]
            "studio-blk-media-toggle-gal" => Self::StudioBlkMediaToggleGal,
            #[cfg(feature = "admin")]
            "studio-blk-media-pick" => Self::StudioBlkMediaPick,
            #[cfg(feature = "admin")]
            "studio-blk-media-add-url" => Self::StudioBlkMediaAddUrl,
            #[cfg(feature = "admin")]
            "studio-blk-media-field" => Self::StudioBlkMediaField,
            #[cfg(feature = "admin")]
            "studio-blk-media-tikz" => Self::StudioBlkMediaTikz,
            #[cfg(feature = "admin")]
            "studio-blk-media-move" => Self::StudioBlkMediaMove,
            #[cfg(feature = "admin")]
            "studio-blk-media-del" => Self::StudioBlkMediaDel,
            #[cfg(feature = "admin")]
            "studio-blk-media-save" => Self::StudioBlkMediaSave,
            #[cfg(feature = "admin")]
            "studio-new-chapter-modal" => Self::StudioNewChapterModal,
            #[cfg(feature = "admin")]
            "studio-ch-create" => Self::StudioChCreate,
            #[cfg(feature = "admin")]
            "studio-new-prob-modal" => Self::StudioNewProbModal,
            #[cfg(feature = "admin")]
            "studio-prob-create" => Self::StudioProbCreate,
            #[cfg(feature = "admin")]
            "studio-open-res-manager" => Self::StudioOpenResManager,
            #[cfg(feature = "admin")]
            "studio-res-tab" => Self::StudioResTab,
            #[cfg(feature = "admin")]
            "studio-ch-rename" => Self::StudioChRename,
            #[cfg(feature = "admin")]
            "studio-ch-delete" => Self::StudioChDelete,
            #[cfg(feature = "admin")]
            "studio-res-open" => Self::StudioResOpen,
            #[cfg(feature = "admin")]
            "studio-res-create" => Self::StudioResCreate,
            #[cfg(feature = "admin")]
            "studio-res-move" => Self::StudioResMove,
            #[cfg(feature = "admin")]
            "studio-res-delete" => Self::StudioResDelete,
            #[cfg(feature = "admin")]
            "studio-import-toggle-paste" => Self::StudioImportTogglePaste,
            #[cfg(feature = "admin")]
            "studio-import-paste-input" => Self::StudioImportPasteInput,
            #[cfg(feature = "admin")]
            "studio-import-analyze" => Self::StudioImportAnalyze,
            #[cfg(feature = "admin")]
            "studio-import-commit" => Self::StudioImportCommit,
            #[cfg(feature = "admin")]
            "studio-history-modal" => Self::StudioHistoryModal,
            #[cfg(feature = "admin")]
            "studio-history-load" => Self::StudioHistoryLoad,
            #[cfg(feature = "admin")]
            "studio-media-modal" => Self::StudioMediaModal,
            #[cfg(feature = "admin")]
            "studio-media-upload" => Self::StudioMediaUpload,
            #[cfg(feature = "admin")]
            "studio-media-delete" => Self::StudioMediaDelete,
            #[cfg(feature = "admin")]
            "studio-copy-media" => Self::StudioCopyMedia,
            #[cfg(feature = "admin")]
            "studio-format" => Self::StudioFormat,
            #[cfg(feature = "admin")]
            "studio-download" => Self::StudioDownload,
            #[cfg(feature = "admin")]
            "studio-revert" => Self::StudioRevert,
            #[cfg(feature = "admin")]
            "studio-publish" => Self::StudioPublish,
            #[cfg(feature = "admin")]
            "studio-print" => Self::StudioPrint,
            #[cfg(feature = "admin")]
            "studio-xp-set" => Self::StudioXpSet,
            #[cfg(feature = "admin")]
            "studio-xp-arr" => Self::StudioXpArr,

            _ => return None,
        })
    }

    /// Retourne `true` pour les actions appartenant au domaine Admin/Studio.
    #[cfg(feature = "admin")]
    pub const fn is_admin_or_studio(self) -> bool {
        matches!(
            self,
            Self::AdminLogin
                | Self::AdminLogout
                | Self::AdminRefreshSession
                | Self::AdminTab
                | Self::AdminPilotClass
                | Self::AdminPilotChapter
                | Self::AdminPilotRefreshSensors
                | Self::AdminPilotSave
                | Self::AdminPilotRemove
                | Self::AdminToggleSb
                | Self::AdminToggleDrawer
                | Self::AdminCloseDrawer
                | Self::AdminTheme
                | Self::AdminOpenClass
                | Self::AdminTreeClass
                | Self::AdminTreeCh
                | Self::AdminTreeSearch
                | Self::AdminRunAudit
                | Self::AdminOvDel
                | Self::AdminOvClear
                | Self::AdminUsersSearch
                | Self::AdminUsersRole
                | Self::AdminUsersClass
                | Self::AdminUsersSort
                | Self::AdminUserStatus
                | Self::AdminOpenUserConfig
                | Self::AdminUserConfigSave
                | Self::AdminUserSetPassword
                | Self::AdminOpenPortfolio
                | Self::AdminPfRefresh
                | Self::AdminPfTab
                | Self::AdminPfCh
                | Self::AdminPfCopyReport
                | Self::AdminPfNotify
                | Self::AdminUserDel
                | Self::AdminAddUserModal
                | Self::AdminAddUserSubmit
                | Self::AdminNotifSubtab
                | Self::AdminNotifClearTarget
                | Self::AdminNotifReuse
                | Self::AdminSendNotif
                | Self::AdminClearNotif
                | Self::AdminUnlockCh
                | Self::AdminJournalFilter
                | Self::StudioClass
                | Self::StudioFilter
                | Self::StudioToggleRail
                | Self::StudioToggleCh
                | Self::StudioOpen
                | Self::StudioMode
                | Self::StudioJsonInput
                | Self::StudioDocSearch
                | Self::StudioJumpSec
                | Self::StudioUndo
                | Self::StudioRedo
                | Self::StudioLatexFmt
                | Self::StudioAddBlkTypePick
                | Self::StudioAddQuizTypePick
                | Self::StudioRevTitle
                | Self::StudioRevTitleAr
                | Self::StudioRevSub
                | Self::StudioRevCtx
                | Self::StudioRevSecTitle
                | Self::StudioRevSecTitleAr
                | Self::StudioRevBlkTitle
                | Self::StudioRevBlkContent
                | Self::StudioRevBlkType
                | Self::StudioRevBlkMove
                | Self::StudioRevBlkInsert
                | Self::StudioRevBlkAdd
                | Self::StudioRevBlkDel
                | Self::StudioRevBlkAddItem
                | Self::StudioRevSecAdd
                | Self::StudioRevSecMove
                | Self::StudioRevSecDel
                | Self::StudioQuizTitle
                | Self::StudioQuizPrompt
                | Self::StudioQuizExp
                | Self::StudioQuizHint
                | Self::StudioQuizOptText
                | Self::StudioQuizOptCorrect
                | Self::StudioQuizBool
                | Self::StudioQuizAnswer
                | Self::StudioQuizAdd
                | Self::StudioQuizType
                | Self::StudioQuizMove
                | Self::StudioQuizDel
                | Self::StudioQuizOptAdd
                | Self::StudioQuizOptDel
                | Self::StudioExoTopic
                | Self::StudioExoDiff
                | Self::StudioExoCtx
                | Self::StudioExoQContent
                | Self::StudioExoQHint
                | Self::StudioExoSqContent
                | Self::StudioExoSqHint
                | Self::StudioExoSqBareme
                | Self::StudioExoQAdd
                | Self::StudioExoQMove
                | Self::StudioExoQDel
                | Self::StudioExoSqAdd
                | Self::StudioExoSqDel
                | Self::StudioOpenMediaEditor
                | Self::StudioBlkMediaToggleGal
                | Self::StudioBlkMediaPick
                | Self::StudioBlkMediaAddUrl
                | Self::StudioBlkMediaField
                | Self::StudioBlkMediaTikz
                | Self::StudioBlkMediaMove
                | Self::StudioBlkMediaDel
                | Self::StudioBlkMediaSave
                | Self::StudioNewChapterModal
                | Self::StudioChCreate
                | Self::StudioNewProbModal
                | Self::StudioProbCreate
                | Self::StudioOpenResManager
                | Self::StudioResTab
                | Self::StudioChRename
                | Self::StudioChDelete
                | Self::StudioResOpen
                | Self::StudioResCreate
                | Self::StudioResMove
                | Self::StudioResDelete
                | Self::StudioImportTogglePaste
                | Self::StudioImportPasteInput
                | Self::StudioImportAnalyze
                | Self::StudioImportCommit
                | Self::StudioHistoryModal
                | Self::StudioHistoryLoad
                | Self::StudioMediaModal
                | Self::StudioMediaUpload
                | Self::StudioMediaDelete
                | Self::StudioCopyMedia
                | Self::StudioFormat
                | Self::StudioDownload
                | Self::StudioRevert
                | Self::StudioPublish
                | Self::StudioPrint
                | Self::StudioXpSet
                | Self::StudioXpArr
        )
    }
}

/// Formate l'attribut HTML `data-action="..."` à partir d'une variante typée [`Action`].
/// C'est l'unique fonction autorisée pour émettre un `data-action` dans les vues Rust.
#[inline]
pub fn data_action(action: Action) -> String {
    format!(r#"data-action="{}""#, action.as_str())
}

/// Formate un sélecteur CSS `[data-action="..."]` à partir d'une variante typée [`Action`].
#[inline]
pub fn action_selector(action: Action) -> String {
    format!(r#"[data-action="{}"]"#, action.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const STUDENT_ACTIONS: &[Action] = &[
        Action::RetryLoad,
        Action::SbToggle,
        Action::SbTheme,
        Action::ToggleTheme,
        Action::ToggleLang,
        Action::SetLang,
        Action::SetTheme,
        Action::SetClass,
        Action::SbOrient,
        Action::SbHelp,
        Action::OpenSettings,
        Action::LoginChangePhone,
        Action::GoLogin,
        Action::RequireAccount,
        Action::StudentPhoneSubmit,
        Action::StudentGoogleLogin,
        Action::StudentLogout,
        Action::StudentContinueGuest,
        Action::SetPalette,
        Action::ToggleSound,
        Action::ToggleFree,
        Action::SettingsSave,
        Action::ExportBackup,
        Action::ResetProgress,
        Action::CloudSync,
        Action::Keydown,
        Action::ModalClose,
        Action::ModalClosed,
        Action::OrientTab,
        Action::OrientMode,
        Action::MediaZoom,
        Action::LightboxClose,
        Action::RoleFilter,
        Action::PickClass,
        Action::DashTab,
        Action::DashToggleChapter,
        Action::ProbView,
        Action::ExamFilter,
        Action::ExamOpen,
        Action::OlyScope,
        Action::OlyYear,
        Action::OlySort,
        Action::OlyReset,
        Action::ConcSchool,
        Action::ConcKind,
        Action::CadreDomain,
        Action::CadreStatus,
        Action::CadreReset,
        Action::CadreToggle,
        Action::RevJump,
        Action::RevTheme,
        Action::RevZoom,
        Action::RevSeyes,
        Action::RevToggleAll,
        Action::RevToggleBlanks,
        Action::RevPrint,
        Action::RevMarkDone,
        Action::RevToggleBlock,
        Action::RevSyncDom,
        Action::LessonProgress,
        Action::FocusNavBlock,
        Action::FocusPrev,
        Action::FocusNext,
        Action::FocusGoto,
        Action::FocusToggleMode,
        Action::FocusClose,
        Action::FocusClosed,
        Action::ToggleBlank,
        Action::CheckBlank,
        Action::BlankChoices,
        Action::ExoPrint,
        Action::PrintOpt,
        Action::PrintPreset,
        Action::PrintTogglePv,
        Action::PrintNav,
        Action::PrintClose,
        Action::PrintClosed,
        Action::PrintConfirm,
        Action::ExoZoom,
        Action::ExoPaper,
        Action::ExoPoints,
        Action::ExoToggleAllHints,
        Action::ExoToggleHint,
        Action::ExoOpenEval,
        Action::EvalSave,
        Action::QuizPick,
        Action::QuizInput,
        Action::QuizMove,
        Action::QuizSubmit,
        Action::QuizPrev,
        Action::QuizSkip,
        Action::QuizNext,
        Action::QuizHint,
        Action::QuizRetry,
        Action::QuizRetryWrong,
    ];

    #[cfg(feature = "admin")]
    const ADMIN_STUDIO_ACTIONS: &[Action] = &[
        Action::AdminLogin,
        Action::AdminLogout,
        Action::AdminRefreshSession,
        Action::AdminTab,
        Action::AdminPilotClass,
        Action::AdminPilotChapter,
        Action::AdminPilotRefreshSensors,
        Action::AdminPilotSave,
        Action::AdminPilotRemove,
        Action::AdminToggleSb,
        Action::AdminToggleDrawer,
        Action::AdminCloseDrawer,
        Action::AdminTheme,
        Action::AdminOpenClass,
        Action::AdminTreeClass,
        Action::AdminTreeCh,
        Action::AdminTreeSearch,
        Action::AdminRunAudit,
        Action::AdminOvDel,
        Action::AdminOvClear,
        Action::AdminUsersSearch,
        Action::AdminUsersRole,
        Action::AdminUsersClass,
        Action::AdminUsersSort,
        Action::AdminUserStatus,
        Action::AdminOpenUserConfig,
        Action::AdminUserConfigSave,
        Action::AdminUserSetPassword,
        Action::AdminOpenPortfolio,
        Action::AdminPfRefresh,
        Action::AdminPfTab,
        Action::AdminPfCh,
        Action::AdminPfCopyReport,
        Action::AdminPfNotify,
        Action::AdminUserDel,
        Action::AdminAddUserModal,
        Action::AdminAddUserSubmit,
        Action::AdminNotifSubtab,
        Action::AdminNotifClearTarget,
        Action::AdminNotifReuse,
        Action::AdminSendNotif,
        Action::AdminClearNotif,
        Action::AdminUnlockCh,
        Action::AdminJournalFilter,
        Action::StudioClass,
        Action::StudioFilter,
        Action::StudioToggleRail,
        Action::StudioToggleCh,
        Action::StudioOpen,
        Action::StudioMode,
        Action::StudioJsonInput,
        Action::StudioDocSearch,
        Action::StudioJumpSec,
        Action::StudioUndo,
        Action::StudioRedo,
        Action::StudioLatexFmt,
        Action::StudioAddBlkTypePick,
        Action::StudioAddQuizTypePick,
        Action::StudioRevTitle,
        Action::StudioRevTitleAr,
        Action::StudioRevSub,
        Action::StudioRevCtx,
        Action::StudioRevSecTitle,
        Action::StudioRevSecTitleAr,
        Action::StudioRevBlkTitle,
        Action::StudioRevBlkContent,
        Action::StudioRevBlkType,
        Action::StudioRevBlkMove,
        Action::StudioRevBlkInsert,
        Action::StudioRevBlkAdd,
        Action::StudioRevBlkDel,
        Action::StudioRevBlkAddItem,
        Action::StudioRevSecAdd,
        Action::StudioRevSecMove,
        Action::StudioRevSecDel,
        Action::StudioQuizTitle,
        Action::StudioQuizPrompt,
        Action::StudioQuizExp,
        Action::StudioQuizHint,
        Action::StudioQuizOptText,
        Action::StudioQuizOptCorrect,
        Action::StudioQuizBool,
        Action::StudioQuizAnswer,
        Action::StudioQuizAdd,
        Action::StudioQuizType,
        Action::StudioQuizMove,
        Action::StudioQuizDel,
        Action::StudioQuizOptAdd,
        Action::StudioQuizOptDel,
        Action::StudioExoTopic,
        Action::StudioExoDiff,
        Action::StudioExoCtx,
        Action::StudioExoQContent,
        Action::StudioExoQHint,
        Action::StudioExoSqContent,
        Action::StudioExoSqHint,
        Action::StudioExoSqBareme,
        Action::StudioExoQAdd,
        Action::StudioExoQMove,
        Action::StudioExoQDel,
        Action::StudioExoSqAdd,
        Action::StudioExoSqDel,
        Action::StudioOpenMediaEditor,
        Action::StudioBlkMediaToggleGal,
        Action::StudioBlkMediaPick,
        Action::StudioBlkMediaAddUrl,
        Action::StudioBlkMediaField,
        Action::StudioBlkMediaTikz,
        Action::StudioBlkMediaMove,
        Action::StudioBlkMediaDel,
        Action::StudioBlkMediaSave,
        Action::StudioNewChapterModal,
        Action::StudioChCreate,
        Action::StudioNewProbModal,
        Action::StudioProbCreate,
        Action::StudioOpenResManager,
        Action::StudioResTab,
        Action::StudioChRename,
        Action::StudioChDelete,
        Action::StudioResOpen,
        Action::StudioResCreate,
        Action::StudioResMove,
        Action::StudioResDelete,
        Action::StudioImportTogglePaste,
        Action::StudioImportPasteInput,
        Action::StudioImportAnalyze,
        Action::StudioImportCommit,
        Action::StudioHistoryModal,
        Action::StudioHistoryLoad,
        Action::StudioMediaModal,
        Action::StudioMediaUpload,
        Action::StudioMediaDelete,
        Action::StudioCopyMedia,
        Action::StudioFormat,
        Action::StudioDownload,
        Action::StudioRevert,
        Action::StudioPublish,
        Action::StudioPrint,
        Action::StudioXpSet,
        Action::StudioXpArr,
    ];

    #[test]
    fn action_roundtrip_and_uniqueness() {
        let mut seen = HashSet::new();
        for &act in STUDENT_ACTIONS {
            let s = act.as_str();
            assert!(seen.insert(s), "Duplicate action string: {s}");
            assert_eq!(Action::parse(s), Some(act), "Roundtrip failed for {s}");
            assert_eq!(data_action(act), format!(r#"data-action="{s}""#));
            assert_eq!(action_selector(act), format!(r#"[data-action="{s}"]"#));
        }
        #[cfg(feature = "admin")]
        for &act in ADMIN_STUDIO_ACTIONS {
            let s = act.as_str();
            assert!(seen.insert(s), "Duplicate admin/studio action string: {s}");
            assert_eq!(Action::parse(s), Some(act), "Roundtrip failed for {s}");
            assert!(act.is_admin_or_studio());
        }
        assert_eq!(Action::parse("unknown-typo-action"), None);
    }

    #[test]
    fn no_raw_data_action_strings_left_in_rust_sources() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let src_dir = manifest_dir.join("src");
        let mut offenders = Vec::new();
        scan_dir(&src_dir, &src_dir, &mut offenders);
        assert!(
            offenders.is_empty(),
            "Raw `data-action=` strings found outside actions.rs:\n{}",
            offenders.join("\n")
        );
    }

    fn scan_dir(root: &std::path::Path, dir: &std::path::Path, offenders: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                scan_dir(root, &p, offenders);
            } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                let rel = p.strip_prefix(root).unwrap_or(&p).display().to_string();
                if rel == "actions.rs" {
                    continue;
                }
                let Ok(txt) = std::fs::read_to_string(&p) else { continue };
                for (idx, line) in txt.lines().enumerate() {
                    if line.contains("data-action=") {
                        // Allow compile-time typed `maud` attributes: `data-action=(Action::...)`
                        let is_typed_maud = line.contains("data-action=(Action::")
                            && !line.contains("data-action=\"")
                            && !line.contains("data-action='");
                        if !is_typed_maud {
                            offenders.push(format!("{rel}:{}: {}", idx + 1, line.trim()));
                        }
                    }
                }
            }
        }
    }
}

impl maud::Render for Action {
    fn render_to(&self, buffer: &mut String) {
        buffer.push_str(self.as_str());
    }
}
