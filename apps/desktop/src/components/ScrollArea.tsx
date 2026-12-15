import type { ReactNode } from "react";
import * as ScrollAreaPrimitive from "@radix-ui/react-scroll-area";

interface ScrollAreaProps {
  children: ReactNode;
  className?: string;
  viewportClassName?: string;
}

export function ScrollArea({ children, className = "", viewportClassName = "" }: ScrollAreaProps) {
  return (
    <ScrollAreaPrimitive.Root className={`const-scroll-root ${className}`}>
      <ScrollAreaPrimitive.Viewport className={`const-scroll-viewport ${viewportClassName}`}>
        {children}
      </ScrollAreaPrimitive.Viewport>
      <ScrollAreaPrimitive.Scrollbar orientation="vertical" className="const-scrollbar">
        <ScrollAreaPrimitive.Thumb className="const-scroll-thumb" />
      </ScrollAreaPrimitive.Scrollbar>
      <ScrollAreaPrimitive.Corner />
    </ScrollAreaPrimitive.Root>
  );
}
