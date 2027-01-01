export type Theme = 'auto' | 'clair' | 'sombre';
export const CLAIR: Readonly<Record<string, string>>;
export type Point = [number, number];
export interface ParametresTirage {
  n: number; k: number; mode?: 'remise' | 'successif' | 'simultane';
  seuil?: number; essais?: number; graine?: number;
}
export interface ResultatTirage extends Required<ParametresTirage> {
  lieu: 'local' | 'serveur'; moteur: 'rust' | 'wasm';
  cardinal: number; favorables: number[]; etapes: number[][]; observes: number[];
}
export function simulerTirages(options: ParametresTirage, execution?: {
  lieu?: 'auto' | 'serveur' | 'local'; signal?: AbortSignal;
}): Promise<ResultatTirage>;
/** Un nombre règle une variable, un couple règle un point. */
export type Valeurs = Record<string, number | Point>;
export function denombre(n: number, k: number, options?: {
  mode?: 'remise' | 'successif' | 'simultane'; premier?: number; somme?: number; seuil?: number; compte?: number;
}): { readonly cardinal: number; readonly issues: readonly (readonly number[])[] };
export interface Mission { texte: string; reste: number }
/** Réponse à « Vérifier » : chaque objectif de la figure, atteint ou non. */
export interface Verdict { juste: boolean; essais: number; missions: { texte: string; ok: boolean }[] }
export interface Camera { x: number; y: number; zoom: number; azimut?: number; elevation?: number }
/** Trajet interpolé sur un temps linéaire normalisé entre 0 et 1. */
export function parcoursCamera(depart: Camera, plans: Partial<Camera>[], duree?: number): (u: number) => Camera;
export function objectif(c: { x: string; y: string; zoom: string }): (env: { lire(nom: string): number | undefined }) => Camera;
export interface Options {
  code?: string;
  /** Valeurs initiales données par la page. */
  variables?: Valeurs;
  /** Taille du texte des étiquettes, en pixels (14). */
  police?: number;
  hauteurMax?: number;
  echelle?: number;
  /** xmin, xmax, ymin, ymax. Remplace la directive « %! vue ». */
  vue?: [number, number, number, number];
  theme?: Theme;
  /** Remplace des couleurs : { blue: '#3b6', black: '#222' }. */
  couleurs?: Record<string, string>;
  /** Affiche curseurs et boutons (true). */
  commandes?: boolean;
  /** Planche fixe, sans lecteur ni poignées, avec mise à l'échelle selon la largeur disponible. */
  fixe?: boolean;
  pauseHorsEcran?: boolean;
  /** WebGL 2 pour les nappes en mouvement. Par défaut, seulement si accéléré. */
  gpu?: boolean;
  description?: string;
  /** Valeurs à la fin de chaque étape : les étiquettes trouvent une place bonne pour toutes. */
  etats?: Valeurs[];
  /** Coin en haut à droite à garder libre, en pixels. */
  reserve?: () => { w: number; h: number } | null;
  /** « fixes » : aucune étiquette n'est déplacée. */
  etiquettes?: 'fixes';
  onChange?: (variables: Record<string, number>, figure: Figure) => void;
  onMission?: (m: Mission, figure: Figure) => void;
  onVerdict?: (v: Verdict, figure: Figure) => void;
  onFin?: (variables: Record<string, number>, figure: Figure) => void;
  onErreur?: (e: Error, figure: Figure) => void;
  onRendu?: (scene: unknown, figure: Figure) => void;
}
export interface Temps { v: Valeurs; duree?: number | null; allure?: 'lisse' | 'lineaire' | 'lance' | 'pose' | 'rebond'; cascade?: boolean }
export function scenario(texte: string): Temps[];
export interface Peinture { X(x: number): number; Y(y: number): number; k: number; V: Record<string, number>; t?: number; couleur(nom: string): string | null }
export interface Lisibilite { traits: number; etiquettes: number; coupees: number; superposees: number; barrees: number; /** Noms plus proches d'un autre point que du leur. */ ambigues: number }
export class Figure {
  constructor(hote: HTMLElement, options?: Options | string);
  readonly code: string;
  readonly vueCamera: Camera | null;
  /** Centre en unités du dessin, zoom relatif, angles en degrés. null rétablit le cadrage du code. */
  camera(cible: Partial<Camera> | Partial<Camera>[] | null, ms?: number): Promise<this>;
  readonly variables: Record<string, number>;
  readonly points: Record<string, Point>;
  readonly temps: { rendu: number; images: number; fps: number; support: 'svg' | 'webgl2' };
  remplace(code: string): this;
  regle(valeurs: Valeurs): this;
  /** Valeurs données par la page pour les « \def » du code : fig.habille({ vu: 1 }). Elles ne comptent pas comme un geste de l'élève. */
  habille(valeurs: Record<string, number>): this;
  /** Un texte avec les valeurs du moment : fig.avecValeurs('$\\num{\\a}$'). */
  avecValeurs(texte: string): string;
  /** Comme si l'élève touchait l'objet n ; i : son numéro dans un « touche … fois », ou la valeur d'un choix. */
  touche(n: string, i?: number): boolean;
  /** Pose la tuile n dans la case k (1 pour la première) ; 0 la rend à la réserve. */
  posee(n: string, k: number): boolean;
  /** Tape un signe dans une réponse à écrire ; « efface » retire le dernier. Sans n : la case active. */
  tape(k: string, n?: string): boolean;
  /** Écrit toute la réponse n d'un coup : fig.ecris('K', '5/3'). */
  ecris(n: string, s: string): boolean;
  /** Juge la réponse affichée d'une figure « %! verifie » ; null pour une autre figure. */
  verifie(): Verdict | null;
  /** Valeurs, ou suite de temps : « u=1, v=1 ~cascade | k=2 ~rebond 0.8s ». */
  anime(valeurs: Valeurs | string | Temps[], ms?: number): Promise<this>;
  suspend(): this; reprend(): boolean; arrete(): this;
  joue(): this; pause(): this; recommence(): this;
  /** Avance la simulation de dt secondes. */
  avance(dt: number): this;
  fige(oui?: boolean): this;
  theme(t?: Theme): this;
  peint(f: (ctx: CanvasRenderingContext2D, p: Peinture) => void): this;
  latex(o?: { document?: boolean }): string;
  sur(type: 'change' | 'mission' | 'verdict' | 'fin' | 'erreur' | 'rendu', f: (x: any, figure: Figure) => void): () => void;
  /** Toutes étapes comprises ; null tant que le cœur Rust n'est pas chargé. */
  lisibilite(): Lisibilite | null;
  detruit(): void;
}
export function creerFigure(hote: HTMLElement, options?: Options | string): Figure;
export function monteTout(racine?: ParentNode, options?: Omit<Options, 'code'>): Figure[];
export function definisElement(nom?: string): void;
export function choisisKatex(katex: unknown, couleurs?: Record<string, string>): void;
/** Texte LaTeX (phrase ou étiquette) → HTML sûr. */
export function ecritTexte(texte: string): string;
/** Commandes que rien ne sait écrire dans ce texte. */
export function inconnues(texte: string): string[];
export function versLatex(code: string, valeurs?: Record<string, number>, points?: Record<string, Point>, o?: { document?: boolean; vue?: [number, number, number, number] }): string;
export class ErreurTikz extends Error { /** Ligne fautive du code, à partir de 1. */ ligne?: number }
/** Charge le cœur Rust une fois. Faux s'il manque : les figures se dessinent sans lui. */
export function chargerCoeur(source?: string | Response | Promise<Response>): Promise<boolean>;
export function brancherCoeur(exports: WebAssembly.Exports): boolean;
export function coeurPret(): boolean;
export const version: string;
