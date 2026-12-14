/** Conservation du focus entre deux rendus d'écran. */

import type { ScreenId } from "../shell";

export interface FocusSnapshot {
  readonly screen: ScreenId;
  readonly index: number;
  readonly start: number | null;
  readonly end: number | null;
}

export class FocusKeeper {
  private lastRenderedScreen: ScreenId | null = null;

  constructor(private readonly mount: () => HTMLElement) {}

  wasRendered(screen: ScreenId): boolean {
    return this.lastRenderedScreen === screen;
  }

  capture(screen: ScreenId): FocusSnapshot | null {
    const active = document.activeElement;
    if (!(active instanceof HTMLElement) || active === document.body) return null;
    const focusables = this.focusableElements();
    const index = focusables.indexOf(active);
    if (index < 0) return null;
    if (active instanceof HTMLInputElement || active instanceof HTMLTextAreaElement) {
      return {
        screen,
        index,
        start: active.selectionStart,
        end: active.selectionEnd
      };
    }
    return { screen, index, start: null, end: null };
  }

  restore(snapshot: FocusSnapshot | null, screen: ScreenId): void {
    if (!snapshot || snapshot.screen !== screen) {
      this.focusTitle(screen, true);
      return;
    }
    const target = this.focusableElements()[snapshot.index];
    if (!target) {
      this.focusTitle(screen, true);
      return;
    }
    target.focus();
    if (
      snapshot.start !== null &&
      (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)
    ) {
      try {
        target.setSelectionRange(snapshot.start, snapshot.end ?? snapshot.start);
      } catch {
        // Some input types reject selection ranges; focus is still preserved.
      }
    }
  }

  private focusableElements(): HTMLElement[] {
    return [
      ...this.mount().querySelectorAll<HTMLElement>(
        'input,select,textarea,button,a[href],[tabindex]:not([tabindex="-1"])'
      )
    ];
  }

  private focusTitle(screen: ScreenId, force = false): void {
    if (!force && this.lastRenderedScreen === screen) return;
    this.lastRenderedScreen = screen;
    this.mount().querySelector<HTMLElement>("#screenTitle")?.focus();
  }
}
