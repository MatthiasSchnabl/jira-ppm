"use client";

import Link from "next/link";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Users, Clock, Plus, ArrowRight, AlertCircle } from "lucide-react";
import { useUsers, useWorkCalendars } from "@/lib/hooks";
import { AddUserDialog } from "@/components/users/add-user-dialog";
import { ApiError } from "@/lib/api";

export default function Dashboard() {
  const { data: users, isLoading: usersLoading, error: usersError } = useUsers();
  const { data: calendars, isLoading: calendarsLoading, error: calendarsError } = useWorkCalendars();

  const userCount = users?.length || 0;
  const calendarCount = calendars?.length || 0;
  
  const isCalendarsServerError = calendarsError instanceof ApiError && calendarsError.status >= 500;
  const isUsersServerError = usersError instanceof ApiError && usersError.status >= 500;

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold">Dashboard</h1>
          <p className="text-muted-foreground">
            Übersicht über Ihre Ressourcen und Arbeitszeitmodelle
          </p>
        </div>
      </div>

      {/* Übersichtskarten */}
      <div className="grid gap-4 md:grid-cols-2">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Benutzer</CardTitle>
            <Users className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            {usersError ? (
              <div className="space-y-2">
                <div className="flex items-center gap-2 text-destructive">
                  <AlertCircle className="h-4 w-4" />
                  <span className="text-sm font-medium">Fehler</span>
                </div>
                <p className="text-xs text-muted-foreground">
                  {isUsersServerError 
                    ? "Server-Fehler beim Laden"
                    : usersError instanceof Error 
                      ? usersError.message 
                      : "Unbekannter Fehler"}
                </p>
                {isUsersServerError && (
                  <p className="text-xs text-muted-foreground">
                    HTTP {(usersError as ApiError).status}
                  </p>
                )}
              </div>
            ) : (
              <>
                <div className="text-2xl font-bold">
                  {usersLoading ? "..." : userCount}
                </div>
                <p className="text-xs text-muted-foreground">
                  Registrierte Benutzer im System
                </p>
              </>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Arbeitszeitmodelle</CardTitle>
            <Clock className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            {calendarsError ? (
              <div className="space-y-2">
                <div className="flex items-center gap-2 text-destructive">
                  <AlertCircle className="h-4 w-4" />
                  <span className="text-sm font-medium">Fehler</span>
                </div>
                <p className="text-xs text-muted-foreground">
                  {isCalendarsServerError 
                    ? "Server-Fehler beim Laden"
                    : calendarsError instanceof Error 
                      ? calendarsError.message 
                      : "Unbekannter Fehler"}
                </p>
                {isCalendarsServerError && (
                  <p className="text-xs text-muted-foreground">
                    HTTP {(calendarsError as ApiError).status}
                  </p>
                )}
              </div>
            ) : (
              <>
                <div className="text-2xl font-bold">
                  {calendarsLoading ? "..." : calendarCount}
                </div>
                <p className="text-xs text-muted-foreground">
                  Aktive Arbeitszeitmodelle
                </p>
              </>
            )}
          </CardContent>
        </Card>
      </div>

      {/* Schnellzugriff */}
      <div className="grid gap-4 md:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Ressourcen verwalten</CardTitle>
            <CardDescription>
              Benutzer hinzufügen, bearbeiten und mit Jira synchronisieren
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <Link href="/resources">
              <Button className="w-full">
                <Users className="mr-2 h-4 w-4" />
                Ressourcen öffnen
                <ArrowRight className="ml-2 h-4 w-4" />
              </Button>
            </Link>
            <AddUserDialog>
              <Button variant="outline" className="w-full">
                <Plus className="mr-2 h-4 w-4" />
                Neuen Benutzer hinzufügen
              </Button>
            </AddUserDialog>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Arbeitszeiten verwalten</CardTitle>
            <CardDescription>
              Arbeitszeitmodelle erstellen und Benutzern zuweisen
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <Link href="/working-hours">
              <Button className="w-full">
                <Clock className="mr-2 h-4 w-4" />
                Arbeitszeiten öffnen
                <ArrowRight className="ml-2 h-4 w-4" />
              </Button>
            </Link>
            <Link href="/working-hours">
              <Button variant="outline" className="w-full">
                <Plus className="mr-2 h-4 w-4" />
                Neues Modell erstellen
              </Button>
            </Link>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
