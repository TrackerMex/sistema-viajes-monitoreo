// Dialog de shadcn adaptado al modal de Tracker, sin animación ni zoom.
import { Dialog as Base } from "@base-ui/react/dialog";
import { cn } from "@/lib/utils";

const Dialog = Base.Root;
const DialogClose = Base.Close;
function DialogContent({ className, ...props }: Base.Popup.Props) {
  return (
    <Base.Portal>
      <Base.Backdrop data-slot="dialog-overlay" className="fixed inset-0 z-50 bg-velo" />
      <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center p-4">
        <Base.Popup
          data-slot="dialog-content"
          className={cn(
            "pointer-events-auto flex max-h-full min-w-0 w-full max-w-xl flex-col gap-4 overflow-y-auto overscroll-contain rounded-modal bg-popover p-5 text-popover-foreground shadow-modal wrap-break-word focus-visible:foco",
            className,
          )}
          {...props}
        />
      </div>
    </Base.Portal>
  );
}
function DialogTitle({ ...props }: Base.Title.Props) {
  return <Base.Title data-slot="dialog-title" className="text-titulo-tarjeta" {...props} />;
}
export { Dialog, DialogClose, DialogContent, DialogTitle };
