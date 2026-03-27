import { Skeleton } from "@/components/ui/skeleton";

interface LoadingBlockProps {
  rows?: number;
  className?: string;
}

export function LoadingBlock({ rows = 3, className }: LoadingBlockProps) {
  return (
    <div className={className}>
      {Array.from({ length: rows }, (_, index) => (
        <Skeleton
          key={index}
          className="mb-3 h-28 w-full rounded-[1.5rem] last:mb-0"
        />
      ))}
    </div>
  );
}
