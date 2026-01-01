"use client";

import { useState } from "react";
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
  DialogTrigger,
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
import { Badge } from "@/components/ui/badge";
import { Plus, Zap, Loader2 } from "lucide-react";
import { useCreateWorkCalendar } from "@/lib/hooks";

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

const presets = [
  {
    name: "Vollzeit 40h",
    description: "8 Stunden pro Tag, Mo-Fr",
    hours: { mon: 8, tue: 8, wed: 8, thu: 8, fri: 8, sat: 0, sun: 0 },
  },
  {
    name: "Teilzeit 20h",
    description: "4 Stunden pro Tag, Mo-Fr",
    hours: { mon: 4, tue: 4, wed: 4, thu: 4, fri: 4, sat: 0, sun: 0 },
  },
  {
    name: "4-Tage-Woche",
    description: "10 Stunden pro Tag, Mo-Do",
    hours: { mon: 10, tue: 10, wed: 10, thu: 10, fri: 0, sat: 0, sun: 0 },
  },
];

interface AddCalendarDialogProps {
  children?: React.ReactNode;
}

export function AddCalendarDialog({ children }: AddCalendarDialogProps) {
  const [open, setOpen] = useState(false);
  const createMutation = useCreateWorkCalendar();

  const form = useForm<FormValues>({
    resolver: zodResolver(formSchema),
    defaultValues: {
      name: "",
      mon_hours: 8,
      tue_hours: 8,
      wed_hours: 8,
      thu_hours: 8,
      fri_hours: 8,
      sat_hours: 0,
      sun_hours: 0,
    },
  });

  const applyPreset = (preset: typeof presets[0]) => {
    form.setValue("name", preset.name);
    form.setValue("mon_hours", preset.hours.mon);
    form.setValue("tue_hours", preset.hours.tue);
    form.setValue("wed_hours", preset.hours.wed);
    form.setValue("thu_hours", preset.hours.thu);
    form.setValue("fri_hours", preset.hours.fri);
    form.setValue("sat_hours", preset.hours.sat);
    form.setValue("sun_hours", preset.hours.sun);
  };

  const onSubmit = async (values: FormValues) => {
    createMutation.mutate(
      {
        name: values.name,
        mon_hours: values.mon_hours,
        tue_hours: values.tue_hours,
        wed_hours: values.wed_hours,
        thu_hours: values.thu_hours,
        fri_hours: values.fri_hours,
        sat_hours: values.sat_hours || 0,
        sun_hours: values.sun_hours || 0,
      },
      {
        onSuccess: () => {
          form.reset();
          setOpen(false);
        },
      }
    );
  };

  const trigger = children || (
    <Button>
      <Plus className="mr-2 h-4 w-4" />
      Modell hinzufügen
    </Button>
  );

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        {trigger}
      </DialogTrigger>
      <DialogContent className="sm:max-w-[600px]">
        <DialogHeader>
          <DialogTitle>Neues Arbeitszeitmodell</DialogTitle>
          <DialogDescription>
            Erstellen Sie ein neues Arbeitszeitmodell oder verwenden Sie eine Vorlage.
          </DialogDescription>
        </DialogHeader>

        {/* Presets */}
        <div className="space-y-3">
          <h4 className="text-sm font-medium">Vorlagen</h4>
          <div className="grid grid-cols-1 gap-2">
            {presets.map((preset) => (
              <Button
                key={preset.name}
                variant="outline"
                className="justify-start h-auto p-3"
                onClick={() => applyPreset(preset)}
              >
                <div className="flex items-center justify-between w-full">
                  <div className="flex items-center">
                    <Zap className="mr-2 h-4 w-4" />
                    <div className="text-left">
                      <div className="font-medium">{preset.name}</div>
                      <div className="text-xs text-muted-foreground">
                        {preset.description}
                      </div>
                    </div>
                  </div>
                  <Badge variant="secondary">
                    {Object.values(preset.hours).reduce((sum, h) => sum + h, 0)}h/Woche
                  </Badge>
                </div>
              </Button>
            ))}
          </div>
        </div>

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
                onClick={() => setOpen(false)}
                disabled={createMutation.isPending}
              >
                Abbrechen
              </Button>
              <Button type="submit" disabled={createMutation.isPending}>
                {createMutation.isPending ? (
                  <>
                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                    Wird erstellt...
                  </>
                ) : (
                  "Erstellen"
                )}
              </Button>
            </DialogFooter>
          </form>
        </Form>
      </DialogContent>
    </Dialog>
  );
}
