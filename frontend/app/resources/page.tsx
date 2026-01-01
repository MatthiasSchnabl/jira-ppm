"use client";

import { AddUserDialog } from "@/components/users/add-user-dialog";
import { UserTable } from "@/components/users/user-table";

export default function ResourcesPage() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold">Ressourcen</h1>
          <p className="text-muted-foreground">
            Verwalten Sie Ihre Benutzer und deren Jira-Synchronisation
          </p>
        </div>
        <AddUserDialog />
      </div>

      <UserTable />
    </div>
  );
}
