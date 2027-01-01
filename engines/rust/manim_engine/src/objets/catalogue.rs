//! Les noms que connaît une scène. Ces listes servent au lecteur, aux suggestions et au tableau de couverture
//! (doc/guides/MANIM.md) : un nom y figure seulement s'il est réellement pris en charge.
use crate::couleurs::{self, Theme};
use crate::langage::valeurs::{Valeur, texte, vecteur};
use crate::scene::allures;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

pub const FORMES: &[&str] = &["Dot", "SmallDot", "GlowDot", "AnnotationDot", "LabeledDot", "Circle", "Ellipse", "Arc", "ArcBetweenPoints", "TangentialArc", "CurvedArrow", "CurvedDoubleArrow", "Annulus", "AnnularSector", "Sector", "CubicBezier",
    "Line", "DashedLine", "TangentLine", "Arrow", "DoubleArrow", "Vector", "Elbow", "RightAngle", "Angle", "LabeledLine", "LabeledArrow",
    "Square", "Rectangle", "RoundedRectangle", "Triangle", "RegularPolygon", "RegularPolygram", "Polygon", "Polygram", "Star", "ConvexHull", "ArcPolygon", "ArcPolygonFromArcs", "LabeledPolygram", "Cutout", "Union", "Intersection", "Difference", "Exclusion", "ScreenRectangle", "FullScreenRectangle",
    "Label", "AnimatedBoundary", "SVGMobject", "VMobjectFromSVGPath", "ImageMobject", "PMobject", "PGroup", "PointCloudDot",
    "Cross", "SurroundingRectangle", "BackgroundRectangle", "Underline", "Brace", "BraceBetweenPoints", "BraceLabel", "BraceText", "ArcBrace",
    "VMobject", "Mobject", "VGroup", "Group", "VDict", "DashedVMobject", "VectorizedPoint", "Point", "CurvesAsSubmobjects", "TracedPath", "ValueTracker", "ComplexValueTracker"];
pub const TEXTES: &[&str] = &["MathTex", "Tex", "SingleStringMathTex", "Text", "MarkupText", "Paragraph", "Title", "BulletedList", "DecimalNumber", "Integer", "Variable",
    "Matrix", "IntegerMatrix", "DecimalMatrix", "MobjectMatrix", "Table", "MathTable", "IntegerTable", "DecimalTable", "MobjectTable", "Code"];
pub const GRAPHES: &[&str] = &["NumberLine", "UnitInterval", "Axes", "NumberPlane", "ComplexPlane", "PolarPlane", "FunctionGraph", "ParametricFunction", "ImplicitFunction", "BarChart", "SampleSpace", "Graph", "DiGraph", "VectorField", "ArrowVectorField", "StreamLines", "LogBase", "LinearBase"];
pub const ESPACE: &[&str] = &["ThreeDAxes", "Surface", "Sphere", "Cube", "Prism", "Cone", "Cylinder", "Torus", "Dot3D", "Line3D", "Arrow3D", "Polyhedron", "Tetrahedron", "Octahedron", "Icosahedron", "Dodecahedron", "ConvexHull3D", "ThreeDVMobject"];
pub const ANIMATIONS: &[&str] = &["Animation", "Add", "Wait", "Create", "ShowCreation", "Uncreate", "DrawBorderThenFill", "Write", "Unwrite", "AddTextLetterByLetter", "RemoveTextLetterByLetter", "AddTextWordByWord", "TypeWithCursor", "UntypeWithCursor", "ShowIncreasingSubsets", "ShowSubmobjectsOneByOne", "ShowPartial", "SpiralIn",
    "FadeIn", "FadeOut", "GrowFromCenter", "GrowFromPoint", "GrowFromEdge", "GrowArrow", "SpinInFromNothing",
    "Transform", "ReplacementTransform", "TransformFromCopy", "ClockwiseTransform", "CounterclockwiseTransform", "MoveToTarget", "ApplyMethod", "ApplyFunction", "ApplyPointwiseFunction", "ApplyPointwiseFunctionToCenter", "ApplyMatrix", "ApplyComplexFunction",
    "FadeToColor", "ScaleInPlace", "ShrinkToCenter", "Restore", "CyclicReplace", "Swap", "FadeTransform", "FadeTransformPieces", "TransformMatchingTex", "TransformMatchingShapes", "TransformAnimations",
    "Indicate", "FocusOn", "Flash", "Circumscribe", "FlashAround", "ShowPassingFlash", "ShowPassingFlashWithThinningStrokeWidth", "VShowPassingFlash", "Wiggle", "ApplyWave", "Blink", "Rotate", "Rotating", "MoveAlongPath", "Homotopy", "ComplexHomotopy", "SmoothedVectorizedHomotopy", "PhaseFlow",
    "ChangeSpeed", "AnimationGroup", "LaggedStart", "LaggedStartMap", "Succession", "UpdateFromFunc", "UpdateFromAlphaFunc", "MaintainPositionRelativeTo", "ChangeDecimalToValue", "ChangingDecimal", "Broadcast"];
pub const SCENES: &[&str] = &["Scene", "MovingCameraScene", "ZoomedScene", "VectorScene", "LinearTransformationScene", "ThreeDScene", "SpecialThreeDScene"];
/// Formes de pointe, à donner à « tip_shape ».
pub const POINTES: &[&str] = &["ArrowTriangleFilledTip", "ArrowTriangleTip", "ArrowCircleFilledTip", "ArrowCircleTip", "ArrowSquareFilledTip", "ArrowSquareTip", "StealthTip"];
pub const FONCTIONS: &[&str] = &["range", "len", "enumerate", "zip", "list", "tuple", "dict", "int", "float", "str", "bool", "abs", "min", "max", "sum", "round", "sorted", "reversed", "map", "filter", "any", "all", "print", "isinstance", "complex", "divmod", "pow",
    "always_redraw", "always_shift", "always_rotate", "interpolate", "inverse_interpolate", "interpolate_color", "color_gradient", "rgb_to_color", "hex_to_rgb", "ManimColor", "Color", "normalize", "angle_of_vector", "angle_between_vectors", "rotate_vector", "midpoint", "line_intersection", "center_of_mass",
    "squish_rate_func", "not_quite_there", "sigmoid", "choose", "clip", "binary_search", "TikZ"];

/// Réglages de Manim sans objet ici : les accepter en silence ne trompe personne.
pub const SANS_EFFET: &[&str] = &["use_smoothing", "resolution", "should_make_jagged", "tex_template", "tex_environment", "num_components", "suspend_mobject_updating",
    "warn_missing_font", "disable_ligatures", "make_smooth_after_applying_functions", "frozen_frame", "dimension", "aligned_edge_", "subcaption_offset", "use_vectorized", "pre_function_handle_to_anchor_scale_factor", "tolerance_for_point_equality", "stroke_behind_fill", "skip_animations", "type", "seed"];

/// Classes de la documentation officielle (Manim Community, « Reference Manual »), hors formats de fichier et bases internes.
pub const OFFICIELS: &[&str] = &["Add", "Animation", "Wait", "AnimatedBoundary", "TracedPath", "AnimationGroup", "LaggedStart", "LaggedStartMap", "Succession", "AddTextLetterByLetter", "AddTextWordByWord", "Create", "DrawBorderThenFill", "RemoveTextLetterByLetter", "ShowIncreasingSubsets", "ShowPartial", "ShowSubmobjectsOneByOne", "SpiralIn", "TypeWithCursor", "Uncreate", "UntypeWithCursor", "Unwrite", "Write",
    "FadeIn", "FadeOut", "GrowArrow", "GrowFromCenter", "GrowFromEdge", "GrowFromPoint", "SpinInFromNothing", "ApplyWave", "Blink", "Circumscribe", "Flash", "FocusOn", "Indicate", "ShowPassingFlash", "ShowPassingFlashWithThinningStrokeWidth", "Wiggle", "ComplexHomotopy", "Homotopy", "MoveAlongPath", "PhaseFlow", "SmoothedVectorizedHomotopy", "ChangeDecimalToValue", "ChangingDecimal", "Rotate", "Rotating", "Broadcast", "ChangeSpeed",
    "ApplyComplexFunction", "ApplyFunction", "ApplyMatrix", "ApplyMethod", "ApplyPointwiseFunction", "ApplyPointwiseFunctionToCenter", "ClockwiseTransform", "CounterclockwiseTransform", "CyclicReplace", "FadeToColor", "FadeTransform", "FadeTransformPieces", "MoveToTarget", "ReplacementTransform", "Restore", "ScaleInPlace", "ShrinkToCenter", "Swap", "Transform", "TransformAnimations", "TransformFromCopy", "TransformMatchingShapes", "TransformMatchingTex", "MaintainPositionRelativeTo", "UpdateFromAlphaFunc", "UpdateFromFunc",
    "FullScreenRectangle", "ScreenRectangle", "AnnotationDot", "AnnularSector", "Annulus", "Arc", "ArcBetweenPoints", "ArcPolygon", "ArcPolygonFromArcs", "Circle", "CubicBezier", "CurvedArrow", "CurvedDoubleArrow", "Dot", "Ellipse", "LabeledDot", "Sector", "TangentialArc", "Difference", "Exclusion", "Intersection", "Union", "Label", "LabeledArrow", "LabeledLine", "LabeledPolygram", "Angle", "Arrow", "DashedLine", "DoubleArrow", "Elbow", "Line", "RightAngle", "TangentLine", "Vector",
    "ConvexHull", "Cutout", "Polygon", "Polygram", "Rectangle", "RegularPolygon", "RegularPolygram", "RoundedRectangle", "Square", "Star", "Triangle", "BackgroundRectangle", "Cross", "SurroundingRectangle", "Underline", "ArrowCircleFilledTip", "ArrowCircleTip", "ArrowSquareFilledTip", "ArrowSquareTip", "ArrowTriangleFilledTip", "ArrowTriangleTip", "StealthTip", "DiGraph", "Graph", "Axes", "ComplexPlane", "NumberPlane", "PolarPlane", "ThreeDAxes", "FunctionGraph", "ImplicitFunction", "ParametricFunction", "NumberLine", "UnitInterval", "BarChart", "SampleSpace", "LogBase", "ManimBanner",
    "DecimalMatrix", "IntegerMatrix", "Matrix", "MobjectMatrix", "Group", "Mobject", "ArcBrace", "Brace", "BraceBetweenPoints", "BraceLabel", "BraceText", "SVGMobject", "VMobjectFromSVGPath", "DecimalTable", "IntegerTable", "MathTable", "MobjectTable", "Table", "Code", "DecimalNumber", "Integer", "Variable", "BulletedList", "MathTex", "SingleStringMathTex", "Tex", "Title", "MarkupText", "Paragraph", "Text", "MathTypst", "Typst",
    "ConvexHull3D", "Dodecahedron", "Icosahedron", "Octahedron", "Polyhedron", "Tetrahedron", "Arrow3D", "Cone", "Cube", "Cylinder", "Dot3D", "Line3D", "Prism", "Sphere", "Surface", "ThreeDVMobject", "Torus", "ImageMobject", "ImageMobjectFromCamera", "PGroup", "PMobject", "Point", "PointCloudDot", "CurvesAsSubmobjects", "DashedVMobject", "VDict", "VGroup", "VMobject", "VectorizedPoint", "ComplexValueTracker", "ValueTracker", "ArrowVectorField", "StreamLines", "VectorField"];

/// Les noms que pose « from … import * ».
pub fn etoile(m: &str) -> &'static [&'static str] {
    match m {
        "sympy" => super::exact::SYMPY,
        "math" => &["pi", "tau", "e", "inf", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "log", "log10", "log2", "sqrt", "floor", "ceil", "fabs", "radians", "degrees", "hypot", "factorial", "gcd", "comb", "perm"],
        "numpy" => &["pi", "sin", "cos", "tan", "arcsin", "arccos", "arctan", "arctan2", "sinh", "cosh", "tanh", "exp", "log", "sqrt", "floor", "ceil", "sign", "array", "linspace", "arange", "zeros", "ones", "dot", "cross", "linalg"],
        _ => &[],
    }
}

pub fn tous() -> impl Iterator<Item = &'static str> { [FORMES, TEXTES, GRAPHES, ESPACE, super::simulations::CLASSES, super::maillages::CLASSES, ANIMATIONS, POINTES, FONCTIONS].into_iter().flatten().copied() }
pub fn est_connu(n: &str) -> bool { tous().any(|x| x == n) }

/// Part de la documentation officielle prise en charge : noms reconnus, noms absents.
pub fn couverture() -> (Vec<&'static str>, Vec<&'static str>) { OFFICIELS.iter().copied().partition(|n| est_connu(n)) }

/// La référence de doc/guides/MANIM.md, écrite à partir des listes que lit le moteur.
pub fn reference() -> String {
    let code = |l: &[&str]| { let mut l = l.to_vec(); l.sort_unstable_by_key(|x| (x.to_lowercase(), *x)); l.dedup(); l.iter().map(|x| format!("`{x}`")).collect::<Vec<_>>().join(", ") };
    let (oui, non) = couverture();
    let mut s = format!("**{} classes de la documentation officielle sur {}, soit {:.0} %.**\n\n| Famille | Noms reconnus |\n|---|---|\n", oui.len(), OFFICIELS.len(), 100.0 * oui.len() as f64 / OFFICIELS.len() as f64);
    let allures: Vec<&str> = allures::TOUTES.iter().map(|x| x.0).collect();
    let fonctions = [FONCTIONS.to_vec(), super::outils::noms()].concat();
    let methodes = [super::methodes::METHODES, super::complements::METHODES, super::simulations::METHODES].concat();
    for (n, l) in [("Scènes", SCENES), ("Formes et groupes", FORMES), ("Pointes (`tip_shape`)", POINTES), ("Textes et tableaux", TEXTES), ("Repères et graphes", GRAPHES), ("Espace", ESPACE), ("Maillages", super::maillages::CLASSES), ("Simulations", super::simulations::CLASSES), ("Animations", ANIMATIONS), ("Allures (`rate_func`)", &allures[..]), ("Fonctions", &fonctions), ("Méthodes d'un objet", &methodes)] {
        s.push_str(&format!("| {n} | {} |\n", code(l)));
    }
    s.push_str(&format!("| **Pas encore** | {} |\n\n| Bibliothèque | Noms reconnus |\n|---|---|", code(&non)));
    // Les noms à point sont des rouages du moteur : l'auteur ne les écrit pas.
    for (n, mut l) in crate::langage::python::listes() { l.retain(|x| !x.contains('.') && !x.starts_with("__") && *x != "muet"); l.sort_unstable(); l.dedup(); s.push_str(&format!("\n| {n} | {} |", code(&l))); }
    s
}

/// Le nom connu le plus proche, à deux fautes près.
pub fn proche(n: &str) -> Option<&'static str> {
    let ecart = |a: &str, b: &str| {
        let (a, b): (Vec<char>, Vec<char>) = (a.to_lowercase().chars().collect(), b.to_lowercase().chars().collect());
        let mut l: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.iter().enumerate() { let mut coin = l[0]; l[0] = i + 1; for (j, y) in b.iter().enumerate() { let h = l[j + 1]; l[j + 1] = (h + 1).min(l[j] + 1).min(coin + usize::from(x != y)); coin = h; } }
        l[b.len()]
    };
    tous().map(|x| (ecart(n, x), x)).filter(|(d, x)| *d <= 2 && *d * 2 < x.len()).min_by_key(|x| x.0).map(|x| x.1)
}

pub fn constante(n: &str, theme: Theme, cadre: [f64; 2]) -> Option<Valeur> {
    let v = |x: f64, y: f64, z: f64| Some(vecteur([x, y, z]));
    match n {
        "ORIGIN" => v(0.0, 0.0, 0.0), "UP" | "Y_AXIS" => v(0.0, 1.0, 0.0), "DOWN" => v(0.0, -1.0, 0.0), "LEFT" => v(-1.0, 0.0, 0.0), "RIGHT" | "X_AXIS" => v(1.0, 0.0, 0.0),
        "UL" => v(-1.0, 1.0, 0.0), "UR" => v(1.0, 1.0, 0.0), "DL" => v(-1.0, -1.0, 0.0), "DR" => v(1.0, -1.0, 0.0), "OUT" | "Z_AXIS" => v(0.0, 0.0, 1.0), "IN" => v(0.0, 0.0, -1.0),
        "PI" => Some(Valeur::Reel(PI)), "TAU" => Some(Valeur::Reel(TAU)), "DEGREES" => Some(Valeur::Reel(PI / 180.0)),
        "SMALL_BUFF" => Some(Valeur::Reel(0.1)), "MED_SMALL_BUFF" | "DEFAULT_MOBJECT_TO_MOBJECT_BUFFER" => Some(Valeur::Reel(0.25)), "MED_LARGE_BUFF" | "DEFAULT_MOBJECT_TO_EDGE_BUFFER" => Some(Valeur::Reel(0.5)), "LARGE_BUFF" => Some(Valeur::Reel(1.0)),
        "DEFAULT_STROKE_WIDTH" => Some(Valeur::Ent(4)), "DEFAULT_FONT_SIZE" => Some(Valeur::Ent(48)), "DEFAULT_DOT_RADIUS" => Some(Valeur::Reel(0.08)), "DEFAULT_SMALL_DOT_RADIUS" => Some(Valeur::Reel(0.04)), "DEFAULT_DASH_LENGTH" => Some(Valeur::Reel(0.05)), "DEFAULT_ARROW_TIP_LENGTH" => Some(Valeur::Reel(0.35)), "DEFAULT_POINTWISE_FUNCTION_RUN_TIME" => Some(Valeur::Reel(3.0)), "DEFAULT_WAIT_TIME" => Some(Valeur::Reel(1.0)), "SCALE_FACTOR_PER_FONT_POINT" => Some(Valeur::Reel(1.0 / 960.0)), "DEFAULT_QUALITY" => Some(texte("high_quality")),
        "PURE_CYAN" => Some(Valeur::Couleur([0.0, 1.0, 1.0])), "PURE_MAGENTA" => Some(Valeur::Couleur([1.0, 0.0, 1.0])), "PURE_YELLOW" => Some(Valeur::Couleur([1.0, 1.0, 0.0])),
        "QUALITIES" => Some(crate::langage::valeurs::dico([("fourk_quality", 2160, 60), ("production_quality", 1440, 60), ("high_quality", 1080, 60), ("medium_quality", 720, 30), ("low_quality", 480, 15), ("example_quality", 480, 30)].map(|(n, h, i)| (texte(n), crate::langage::valeurs::dico(vec![(texte("pixel_height"), Valeur::Ent(h)), (texte("pixel_width"), Valeur::Ent(h * 16 / 9)), (texte("frame_rate"), Valeur::Ent(i))]))).to_vec())),
        "BOLD" | "ITALIC" | "NORMAL" | "LIGHT" | "THIN" | "MEDIUM" | "SEMIBOLD" | "OBLIQUE" | "ULTRALIGHT" | "SEMILIGHT" | "BOOK" | "ULTRABOLD" | "HEAVY" | "ULTRAHEAVY" => Some(texte(n)),
        "rate_functions" => Some(Valeur::Module("rate_functions")), "config" => Some(Valeur::Module("config")),
        "FRAME_WIDTH" => Some(Valeur::Reel(cadre[0])), "FRAME_HEIGHT" => Some(Valeur::Reel(cadre[1])),
        "__name__" => Some(texte("scene")),
        _ => couleurs::nommee(n, theme).map(Valeur::Couleur).or_else(|| allures::cherche(n).map(|a| Valeur::Allure(Rc::new(a)))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_guide_dit_exactement_ce_que_fait_le_moteur() {
        let guide = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../doc/guides/MANIM.md")).expect("doc/guides/MANIM.md");
        assert!(guide.contains(&reference()), "Référence dépassée : lancez « manim --reference doc/guides/MANIM.md ».");
    }

    #[test]
    fn les_listes_sont_sans_doublon_et_suggerent_le_bon_nom() {
        let mut l: Vec<_> = tous().collect();
        l.sort_unstable();
        let n = l.len();
        l.dedup();
        assert_eq!(n, l.len());
        assert_eq!(proche("circle"), Some("Circle"));
        assert_eq!(proche("FadIn"), Some("FadeIn"));
        assert_eq!(proche("xyz"), None);
    }
}
