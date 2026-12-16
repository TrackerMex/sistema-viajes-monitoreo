// @vitest-environment happy-dom
// sistema-de-diseno, R42: Avatar con iniciales, sin foto.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { Avatar } from "./Avatar";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R42: Avatar", () => {
  it("R42: muestra las iniciales con el nombre completo como nombre accesible", () => {
    render(<Avatar nombre="Ana Pérez" />);
    const avatar = screen.getByRole("img", { name: "Ana Pérez" });
    expect(avatar.textContent).toBe("AP");
    expect(avatar.querySelector("img")).toBeNull();
  });

  it("R42: texto-2 semibold sobre control, en círculo, de 32 o 36 px", () => {
    render(
      <>
        <Avatar nombre="Ana Pérez" />
        <Avatar nombre="Rosa" tamano={36} />
      </>,
    );
    const chico = screen.getByRole("img", { name: "Ana Pérez" });
    expect(clases(chico)).toEqual(
      expect.arrayContaining([
        "rounded-pildora",
        "bg-control",
        "text-texto-2",
        "font-semibold",
        "size-8",
      ]),
    );
    expect(clases(screen.getByRole("img", { name: "Rosa" }))).toContain("size-9");
  });

  it("R42: decorativo va con aria-hidden y sin nombre", () => {
    const { container } = render(<Avatar nombre="Ana Pérez" decorativo />);
    expect(screen.queryByRole("img")).toBeNull();
    expect(container.firstElementChild?.getAttribute("aria-hidden")).toBe("true");
    expect(container.textContent).toBe("AP");
  });

  it("R42: sin nombre muestra UserRound oculto en vez de iniciales", () => {
    const { container } = render(<Avatar nombre="   " decorativo />);
    const icono = container.querySelector("svg");
    expect(clases(icono)).toContain("lucide-user-round");
    expect(icono?.getAttribute("aria-hidden")).toBe("true");
    expect(container.textContent).toBe("");
  });
});
