"use client";

import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import * as z from "zod";
import { format } from "date-fns";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
} from "@/components/ui/form";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { Button } from "@/components/ui/button";
import { Loader2 } from "lucide-react";
import { useWorkCalendars, useAssignWorkCalendar } from "@/lib/hooks";
import type { User } from "@/lib/types";

const formSchema = z.object({
  calendar_id: z.string().min(1, "Bitte wählen Sie ein Arbeitszeitmodell aus"),
  valid_from: z.string().min(1, "Bitte wählen Sie ein Startdatum aus"),
  valid_to: z.string().optional(),
  note: z.string().optional(),
});

type FormValues = z.infer<typeof formSchema>;

interface AssignCalendarDialogProps {
  user: User;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export function AssignCalendarDialog({
  user,
  open,
  onOpenChange,
}: AssignCalendarDialogProps) {
  const assignMutation = useAssignWorkCalendar();
  const { data: calendars } = useWorkCalendars();

  const form = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: {
      calendar_id: "",
      valid_from: format(new Date(), "yyyy-MM-dd"),
      valid_to: "",
      note: "",
    },
  });

  // Reset form when dialog opens
  useEffect(() => {
    if (open) {
      form.reset({
        calendar_id: "",
        valid_from: format(new Date(), "yyyy-MM-dd"),
        valid_to: "",
        note: "",
      });
    }
  }, [open, form]);

  const onSubmit = async (values: FormValues) => {
    assignMutation.mutate(
      {
        email: user.email,
        data: {
          calendar_id: values.calendar_id,
          valid_from: values.valid_from,
          valid_to: values.valid_to || undefined,
          note: values.note || undefined,
        },
      },
      {
        onSuccess: () => {
          form.reset();
          onOpenChange(false);
        },
      }
    );
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle>Arbeitszeitmodell zuweisen</DialogTitle>
          <DialogDescription>
            Weisen Sie dem Benutzer {user.email} ein Arbeitszeitmodell zu.
          </DialogDescription>
        </DialogHeader>

        <Form {...form}>
          <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
            <FormField
              control={form.control}
              name="calendar_id"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Arbeitszeitmodell</FormLabel>
                  <Select onValueChange={field.onChange} value={field.value}>
                    <FormControl>
                      <SelectTrigger>
                        <SelectValue placeholder="Modell auswählen" />
                      </SelectTrigger>
                    </FormControl>
                    <SelectContent>
                      {calendars?.map((calendar) => (
                        <SelectItem key={calendar.id} value={calendar.id}>
                          {calendar.name} ({calendar.monHours + calendar.tueHours + calendar.wedHours + calendar.thuHours + calendar.friHours} Std/Woche)
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  <FormMessage />
                </FormItem>
              )}
            />

            <div className="grid grid-cols-2 gap-4">
              <FormField
                control={form.control}
                name="valid_from"
                render={({ field }) => (
                  <FormItem>
                    <FormLabel>Gültig ab</FormLabel>
                    <FormControl>
                      <Input type="date" {...field} />
                    </FormControl>
                    <FormMessage />
                  </FormItem>
                )}
              />

              <FormField
                control={form.control}
                name="valid_to"
                render={({ field }) => (
                  <FormItem>
                    <FormLabel>Gültig bis (optional)</FormLabel>
                    <FormControl>
                      <Input type="date" {...field} />
                    </FormControl>
                    <FormMessage />
                  </FormItem>
                )}
              />
            </div>

            <FormField
              control={form.control}
              name="note"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Notiz (optional)</FormLabel>
                  <FormControl>
                    <Textarea
                      placeholder="Zusätzliche Informationen zur Zuweisung..."
                      {...field}
                    />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />

            <DialogFooter>
              <Button
                type="button"
                variant="outline"
                onClick={() => onOpenChange(false)}
                disabled={assignMutation.isPending}
              >
                Abbrechen
              </Button>
              <Button type="submit" disabled={assignMutation.isPending}>
                {assignMutation.isPending ? (
                  <>
                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                    Wird zugewiesen...
                  </>
                ) : (
                  "Zuweisen"
                )}
              </Button>
            </DialogFooter>
          </form>
        </Form>
      </DialogContent>
    </Dialog>
  );
}
