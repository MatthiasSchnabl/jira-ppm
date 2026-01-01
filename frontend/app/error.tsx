"use client";

import { useEffect } from "react";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { AlertCircle } from "lucide-react";

export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string };
  reset: () => void;
}) {
  useEffect(() => {
    // Log the error to an error reporting service
    console.error("Error caught by error boundary:", error);
  }, [error]);

  return (
    <div className="flex items-center justify-center min-h-[400px] p-4">
      <Card className="w-full max-w-md">
        <CardHeader>
          <div className="flex items-center gap-2">
            <AlertCircle className="h-5 w-5 text-destructive" />
            <CardTitle>Ein Fehler ist aufgetreten</CardTitle>
          </div>
          <CardDescription>
            Es ist ein unerwarteter Fehler aufgetreten. Bitte versuchen Sie es erneut.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          {error && (
            <div className="text-sm text-muted-foreground bg-muted p-3 rounded-md">
              <strong>Fehler:</strong> {error.message}
              {error.digest && (
                <div className="mt-1 text-xs">
                  Fehler-ID: {error.digest}
                </div>
              )}
            </div>
          )}
          <Button onClick={reset} className="w-full">
            Erneut versuchen
          </Button>
        </CardContent>
      </Card>
    </div>
  );
}

