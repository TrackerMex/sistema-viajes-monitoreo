// Adaptado a tracker (sistema-de-diseno, R40, R41, R28): solo lo que usan el
// menú de la cuenta y el de «Más» (sin submenús, casillas, radios ni atajos),
// más DropdownMenuLinkItem (LinkItem de Base UI) para los elementos que
// navegan; menú en fondo con borde borde, radio chip y sombra flotante, ancho
// que deja partir el texto; elementos de 44 px en cuerpo-chico, resaltado con
// fondo control y el contorno hacia dentro (foco-dentro); aparece con
// transition-opacity y los atributos de Base UI, sin tw-animate-css ni
// desplazamiento; sin opacidades ni modo oscuro.
import * as React from "react";
import { Menu as MenuPrimitive } from "@base-ui/react/menu";
import { cn } from "@/lib/utils";

function DropdownMenu({ ...props }: MenuPrimitive.Root.Props) {
  return <MenuPrimitive.Root data-slot="dropdown-menu" {...props} />;
}

function DropdownMenuTrigger({ ...props }: MenuPrimitive.Trigger.Props) {
  return <MenuPrimitive.Trigger data-slot="dropdown-menu-trigger" {...props} />;
}

function DropdownMenuContent({
  align = "start",
  alignOffset = 0,
  side = "bottom",
  sideOffset = 4,
  className,
  ...props
}: MenuPrimitive.Popup.Props &
  Pick<MenuPrimitive.Positioner.Props, "align" | "alignOffset" | "side" | "sideOffset">) {
  return (
    <MenuPrimitive.Portal>
      <MenuPrimitive.Positioner
        className="isolate z-50"
        align={align}
        alignOffset={alignOffset}
        side={side}
        sideOffset={sideOffset}
      >
        <MenuPrimitive.Popup
          data-slot="dropdown-menu-content"
          className={cn(
            "z-50 max-h-(--available-height) max-w-72 min-w-48 origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-chip border border-borde bg-fondo p-1 text-texto shadow-flotante transition-opacity outline-none focus-visible:foco motion-reduce:transition-none data-[ending-style]:opacity-0 data-[starting-style]:opacity-0",
            className,
          )}
          {...props}
        />
      </MenuPrimitive.Positioner>
    </MenuPrimitive.Portal>
  );
}

function DropdownMenuGroup({ ...props }: MenuPrimitive.Group.Props) {
  return <MenuPrimitive.Group data-slot="dropdown-menu-group" {...props} />;
}

function DropdownMenuLabel({ className, ...props }: MenuPrimitive.GroupLabel.Props) {
  return (
    <MenuPrimitive.GroupLabel
      data-slot="dropdown-menu-label"
      className={cn(
        "px-3 py-2 text-cuerpo-chico font-semibold text-texto wrap-break-word",
        className,
      )}
      {...props}
    />
  );
}

const itemClasses =
  "group/dropdown-menu-item relative flex min-h-11 cursor-default items-center gap-3 rounded-campo px-3 py-2 text-cuerpo-chico text-texto wrap-break-word outline-none select-none data-highlighted:bg-control data-highlighted:foco-dentro data-disabled:pointer-events-none data-disabled:text-texto-tenue [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-5";

function DropdownMenuItem({ className, ...props }: MenuPrimitive.Item.Props) {
  return (
    <MenuPrimitive.Item
      data-slot="dropdown-menu-item"
      className={cn(itemClasses, className)}
      {...props}
    />
  );
}

function DropdownMenuLinkItem({ className, ...props }: MenuPrimitive.LinkItem.Props) {
  return (
    <MenuPrimitive.LinkItem
      data-slot="dropdown-menu-item"
      className={cn(itemClasses, className)}
      {...props}
    />
  );
}

function DropdownMenuSeparator({ className, ...props }: MenuPrimitive.Separator.Props) {
  return (
    <MenuPrimitive.Separator
      data-slot="dropdown-menu-separator"
      className={cn("-mx-1 my-1 h-px bg-separador", className)}
      {...props}
    />
  );
}

export {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuLabel,
  DropdownMenuItem,
  DropdownMenuLinkItem,
  DropdownMenuSeparator,
};

export type DropdownMenuItemProps = React.ComponentProps<typeof DropdownMenuItem>;
