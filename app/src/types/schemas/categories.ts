import { z } from "zod";
import { formFields } from "./fields";
import { movementTypeSchema } from "./movements";

export const createCategorySchema = z.object({
  nombre: formFields.nombre,
  tipo: movementTypeSchema,
  padre_id: z.string().uuid().nullable().optional(),
});

export type CreateCategoryFormValues = z.infer<typeof createCategorySchema>;
