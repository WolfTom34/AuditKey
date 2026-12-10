/**
 * Construction et mise à jour du DOM pour la cible V24.6.5, sans HTML sous forme de texte.
 *
 * Chaque rendu produit un nouvel arbre, puis `patch` le reporte sur l'arbre affiché en gardant
 * les éléments inchangés. Le focus, la saisie en cours et les panneaux dépliés sont conservés.
 *
 * Porté de la maquette V24.6.5 (`src/ui/dom.ts`), sans dépendance au moteur simulé.
 */

export type Child = Node | string | number | false | null | undefined | readonly Child[];

type EventName =
  | "click"
  | "change"
  | "input"
  | "submit"
  | "focusout"
  | "keydown"
  | "toggle"
  | "pointerdown";

type Handler = (event: Event) => void;

export interface Props {
  readonly class?: string;
  readonly style?: string;
  /** Identité stable : deux éléments de clés différentes ne sont jamais réutilisés l'un pour l'autre. */
  readonly key?: string;
  readonly on?: Partial<Record<EventName, Handler>>;
  /** Attribut booléen : présent si `true`, absent sinon. */
  readonly disabled?: boolean;
  readonly readonly?: boolean;
  readonly checked?: boolean;
  readonly selected?: boolean;
  /** Ouverture initiale d'un `<details>` ; l'utilisateur garde ensuite la main. */
  readonly open?: boolean;
  readonly value?: string;
  readonly attrs?: Readonly<Record<string, string | number | boolean | undefined>>;
}

const SVG_NS = "http://www.w3.org/2000/svg";
const keys = new WeakMap<Node, string>();
const handlers = new WeakMap<Node, Partial<Record<EventName, Handler>>>();
const attached = new WeakMap<Node, Set<string>>();
/** Valeurs imposées par le rendu ; les champs absents d'ici appartiennent à l'utilisateur. */
const values = new WeakMap<Node, string>();

function runHandler(this: Element, event: Event): void {
  handlers.get(this)?.[event.type as EventName]?.(event);
}

function setHandlers(element: Element, next: Partial<Record<EventName, Handler>>): void {
  handlers.set(element, next);
  const known = attached.get(element) ?? new Set<string>();
  for (const name of Object.keys(next)) {
    if (known.has(name)) continue;
    element.addEventListener(name, runHandler);
    known.add(name);
  }
  attached.set(element, known);
}

function append(parent: Element, child: Child): void {
  if (child === false || child === null || child === undefined || child === "") return;
  if (Array.isArray(child)) {
    for (const item of child as readonly Child[]) append(parent, item);
    return;
  }
  parent.append(child instanceof Node ? child : document.createTextNode(String(child)));
}

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Props = {},
  ...children: readonly Child[]
): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  if (props.class) element.className = props.class;
  if (props.style) element.setAttribute("style", props.style);
  for (const [name, value] of Object.entries(props.attrs ?? {})) {
    if (value !== undefined) element.setAttribute(name, String(value));
  }
  for (const name of ["disabled", "readonly", "checked", "selected", "open"] as const) {
    if (props[name]) element.setAttribute(name, "");
  }
  if (props.key !== undefined) keys.set(element, props.key);
  for (const child of children) append(element, child);
  if (props.value !== undefined) {
    values.set(element, props.value);
    (element as unknown as HTMLInputElement).value = props.value;
  }
  setHandlers(element, props.on ?? {});
  return element;
}

export function svg(
  tag: string,
  attributes: Readonly<Record<string, string | number>>,
  children: readonly Node[] = []
): SVGElement {
  const element = document.createElementNS(SVG_NS, tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, String(value));
  element.append(...children);
  return element;
}

/** Texte où `**mot**` est mis en gras. */
export function rich(text: string): Child[] {
  return text.split("**").map((part, index) => (index % 2 ? h("b", {}, part) : part));
}

function sameKind(current: Node, next: Node): boolean {
  return (
    current.nodeName === next.nodeName &&
    current.nodeType === next.nodeType &&
    keys.get(current) === keys.get(next) &&
    (!(current instanceof Element) || !(next instanceof Element) || current.id === next.id)
  );
}

function patchNode(current: Node, next: Node): void {
  if (!(current instanceof Element) || !(next instanceof Element)) {
    if (current.nodeValue !== next.nodeValue) current.nodeValue = next.nodeValue;
    return;
  }
  const userControlled = current instanceof HTMLDetailsElement ? "open" : null;
  for (const { name } of [...current.attributes]) {
    if (name !== userControlled && !next.hasAttribute(name)) current.removeAttribute(name);
  }
  for (const { name, value } of [...next.attributes]) {
    if (name !== userControlled && current.getAttribute(name) !== value) {
      current.setAttribute(name, value);
    }
  }
  setHandlers(current, handlers.get(next) ?? {});
  patch(current, [...next.childNodes]);
  if (current instanceof HTMLInputElement && (current.type === "checkbox" || current.type === "radio")) {
    current.checked = next.hasAttribute("checked");
  }
  const value = values.get(next);
  if (value === undefined) {
    values.delete(current);
    return;
  }
  values.set(current, value);
  const field = current as unknown as HTMLInputElement;
  // Un champ en cours de saisie n'est jamais écrasé par un rendu.
  if (field.value !== value && (document.activeElement !== current || current instanceof HTMLSelectElement)) {
    field.value = value;
  }
}

/** Remplace le contenu de `parent` par `next`, en réutilisant les nœuds compatibles. */
export function patch(parent: Element, next: readonly Node[]): void {
  next.forEach((node, index) => {
    const current = parent.childNodes[index];
    if (!current) parent.append(node);
    else if (sameKind(current, node)) patchNode(current, node);
    else current.replaceWith(node);
  });
  while (parent.childNodes.length > next.length) parent.lastChild?.remove();
}

/** Comme `patch`, à partir d'un contenu de même forme que les enfants de `h`. */
export function mount(parent: Element, ...children: readonly Child[]): void {
  patch(parent, [...h("div", {}, children).childNodes]);
}
