// @vitest-environment happy-dom
// sistema-de-diseno, R43: el logo de TrackerMex como imagen de 44 × 44.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { Logo } from "./Logo";

afterEach(cleanup);

describe("R43: Logo", () => {
  it("R43: dibuja /marca/tracker.svg de 44 × 44 con alt «TrackerMex»", () => {
    render(<Logo />);
    const imagen = screen.getByRole("img", { name: "TrackerMex" });
    expect(imagen.getAttribute("src")).toBe("/marca/tracker.svg");
    expect(imagen.getAttribute("width")).toBe("44");
    expect(imagen.getAttribute("height")).toBe("44");
    expect(imagen.className).toContain("size-11");
  });

  it("R43: decorativo (dentro de un enlace que ya se llama «TrackerMex») lleva alt vacío", () => {
    const { container } = render(<Logo decorativo />);
    expect(screen.queryByRole("img", { name: "TrackerMex" })).toBeNull();
    expect(container.querySelector("img")?.getAttribute("alt")).toBe("");
  });
});
