"use client";

export default function GlobalError({
  error,
  reset,
}: {
  error: Error & { digest?: string };
  reset: () => void;
}) {
  return (
    <html lang="de">
      <body>
        <div style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          minHeight: "100vh",
          padding: "1rem",
          fontFamily: "system-ui, -apple-system, sans-serif",
        }}>
          <div style={{
            maxWidth: "28rem",
            width: "100%",
            padding: "1.5rem",
            border: "1px solid #e5e7eb",
            borderRadius: "0.5rem",
            backgroundColor: "#ffffff",
          }}>
            <h2 style={{
              fontSize: "1.25rem",
              fontWeight: "600",
              marginBottom: "0.5rem",
              color: "#111827",
            }}>
              Ein kritischer Fehler ist aufgetreten
            </h2>
            <p style={{
              fontSize: "0.875rem",
              color: "#6b7280",
              marginBottom: "1rem",
            }}>
              Die Anwendung konnte nicht geladen werden. Bitte versuchen Sie es erneut.
            </p>
            {error && (
              <div style={{
                fontSize: "0.875rem",
                color: "#6b7280",
                backgroundColor: "#f9fafb",
                padding: "0.75rem",
                borderRadius: "0.375rem",
                marginBottom: "1rem",
              }}>
                <strong>Fehler:</strong> {error.message}
                {error.digest && (
                  <div style={{ marginTop: "0.25rem", fontSize: "0.75rem" }}>
                    Fehler-ID: {error.digest}
                  </div>
                )}
              </div>
            )}
            <button
              onClick={reset}
              style={{
                width: "100%",
                padding: "0.5rem 1rem",
                backgroundColor: "#111827",
                color: "#ffffff",
                border: "none",
                borderRadius: "0.375rem",
                fontSize: "0.875rem",
                fontWeight: "500",
                cursor: "pointer",
              }}
            >
              Erneut versuchen
            </button>
          </div>
        </div>
      </body>
    </html>
  );
}

