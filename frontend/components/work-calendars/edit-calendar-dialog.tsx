"use client";

import { useEffect } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import * as z from "zod";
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
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";
import { Loader2 } from "lucide-react";
import { useUpdateWorkCalendar } from "@/lib/hooks";
import type { WorkCalendar } from "@/lib/types";

const formSchema = z.object({
  name: z.string().min(1, "Name ist erforderlich"),
  mon_hours: z.number().min(0).max(24),
  tue_hours: z.number().min(0).max(24),
  wed_hours: z.number().min(0).max(24),
  thu_hours: z.number().min(0).max(24),
  fri_hours: z.number().min(0).max(24),
  sat_hours: z.number().min(0).max(24).optional(),
  sun_hours: z.number().min(0).max(24).optional(),
});

type FormValues = z.infer<typeof formSchema>;

interface EditCalendarDialogProps {
  calendar: WorkCalendar;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export function EditCalendarDialog({
  calendar,
  open,
  onOpenChange,
}: EditCalendarDialogProps) {
  const updateMutation = useUpdateWorkCalendar();

  const form = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: {
      name: calendar.name,
      mon_hours: calendar.monHours,
      tue_hours: calendar.tueHours,
      wed_hours: calendar.wedHours,
      thu_hours: calendar.thuHours,
      fri_hours: calendar.friHours,
      sat_hours: calendar.satHours,
      sun_hours: calendar.sunHours,
    },
  });

  // Reset form when calendar changes
  useEffect(() => {
    if (open && calendar) {
      form.reset({
        name: calendar.name,
        mon_hours: calendar.monHours,
        tue_hours: calendar.tueHours,
        wed_hours: calendar.wedHours,
        thu_hours: calendar.thuHours,
        fri_hours: calendar.friHours,
        sat_hours: calendar.satHours,
        sun_hours: calendar.sunHours,
      });
    }
  }, [open, calendar, form]);

  const onSubmit = async (values: FormValues) => {
    updateMutation.mutate(
      {
        id: calendar.id,
        data: {
          name: values.name,
          mon_hours: values.mon_hours,
          tue_hours: values.tue_hours,
          wed_hours: values.wed_hours,
          thu_hours: values.thu_hours,
          fri_hours: values.fri_hours,
          sat_hours: values.sat_hours || 0,
          sun_hours: values.sun_hours || 0,
        },
      },
      {
        onSuccess: () => {
          onOpenChange(false);
        },
      }
    );
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[600px]">
        <DialogHeader>
          <DialogTitle>Arbeitszeitmodell bearbeiten</DialogTitle>
          <DialogDescription>
            Bearbeiten Sie das Arbeitszeitmodell &quot;{calendar.name}&quot;.
          </DialogDescription>
        </DialogHeader>

        <Form {...form}>
          <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
            <FormField
              control={form.control}
              name="name"
              render={({ field }) => (
                <FormItem>
                  <FormLabel>Name</FormLabel>
                  <FormControl>
                    <Input placeholder="z.B. Vollzeit 40h" {...field} />
                  </FormControl>
                  <FormMessage />
                </FormItem>
              )}
            />

            <div className="grid grid-cols-7 gap-2">
              {[
                { key: "mon_hours", label: "Mo" },
                { key: "tue_hours", label: "Di" },
                { key: "wed_hours", label: "Mi" },
                { key: "thu_hours", label: "Do" },
                { key: "fri_hours", label: "Fr" },
                { key: "sat_hours", label: "Sa" },
                { key: "sun_hours", label: "So" },
              ].map(({ key, label }) => (
                <FormField
                  key={key}
                  control={form.control}
                  name={key as keyof FormValues}
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel className="text-xs">{label}</FormLabel>
                      <FormControl>
                        <Input
                          type="number"
                          min="0"
                          max="24"
                          step="0.5"
                          className="text-center"
                          {...field}
                          onChange={(e) => field.onChange(parseFloat(e.target.value) || 0)}
                        />
                      </FormControl>
                      <FormMessage />
                    </FormItem>
                  )}
                />
              ))}
            </div>

            <DialogFooter>
              <Button
                type="button"
                variant="outline"
                onClick={() => onOpenChange(false)}
                disabled={updateMutation.isPending}
              >
                Abbrechen
              </Button>
              <Button type="submit" disabled={updateMutation.isPending}>
                {updateMutation.isPending ? (
                  <>
                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                    Wird gespeichert...
                  </>
                ) : (
                  "Speichern"
                )}
              </Button>
            </DialogFooter>
          </form>
        </Form>
      </DialogContent>
    </Dialog>
  );
}

