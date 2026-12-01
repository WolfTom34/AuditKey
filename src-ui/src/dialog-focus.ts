/**
 * Keyboard focus management for modal dialogs and drawers.
 *
 * The dialog keeps the tab cycle inside its own root, restores focus to the trigger on close,
 * and does not depend on a specific markup beyond `.hidden` and native focusability.
 */

const FOCUSABLE = [
  "a[href]",
  "button:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  '[tabindex]:not([tabindex="-1"])'
].join(",");

export class DialogFocus {
  private previous: HTMLElement | null = null;

  constructor(private readonly root: HTMLElement) {
    if (!this.root.hasAttribute("tabindex")) {
      this.root.setAttribute("tabindex", "-1");
    }
  }

  get isOpen(): boolean {
    return !this.root.classList.contains("hidden");
  }

  open(initial?: HTMLElement | null): void {
    this.previous =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    this.root.classList.remove("hidden");
    const target = initial ?? this.focusable()[0] ?? this.root;
    target.focus();
  }

  close(): void {
    this.root.classList.add("hidden");
    if (this.previous?.isConnected) {
      this.previous.focus();
    }
    this.previous = null;
  }

  /** Keeps Tab and Shift+Tab inside the dialog while it is open. */
  trap(event: KeyboardEvent): void {
    if (!this.isOpen || event.key !== "Tab") {
      return;
    }
    const items = this.focusable();
    if (items.length === 0) {
      event.preventDefault();
      this.root.focus();
      return;
    }
    const first = items[0]!;
    const last = items[items.length - 1]!;
    const active = document.activeElement;
    if (event.shiftKey) {
      if (active === first || !this.root.contains(active)) {
        event.preventDefault();
        last.focus();
      }
      return;
    }
    if (active === last || !this.root.contains(active)) {
      event.preventDefault();
      first.focus();
    }
  }

  private focusable(): HTMLElement[] {
    return Array.from(this.root.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
      (element) => element.closest(".hidden") === null && !element.hasAttribute("hidden")
    );
  }
}
