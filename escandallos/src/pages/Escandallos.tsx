import { useState, useEffect } from "react";
import { useForm, Controller } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { z } from "zod";
import { invoke } from "@tauri-apps/api/core";
import { Pencil, Trash2, Plus, X, ChevronLeft, FileText, RefreshCw } from "lucide-react";
import { exportRecetaPDF, exportEtiquetaRegeneracionPDF } from "../lib/exports";
import SearchBar from "../components/SearchBar";
import SearchableSelect from "../components/SearchableSelect";
import { getAlergenoLabel, getAlergenoColor } from "../lib/alergenos";

const recetaSchema = z.object({
  nombre: z.string().min(1, "El nombre es obligatorio"),
  descripcion: z.string().optional(),
  elaboracion: z.string().optional(),
  conservacion: z.string().optional(),
  regeneracion: z.string().optional(),
  vida_util: z.string().optional(),
  categoria: z.string().optional(),
  porciones: z.string().min(1, "Mínimo 1 porción"),
  tiempo_preparacion: z.string().optional(),
  es_base: z.boolean(),
  precio_venta: z.string().optional(),
  precio_venta_entero: z.string().optional(),
  margen_porcentaje: z.string().optional(),
  peso_por_racion: z.string().optional(),
  iva_porcentaje: z.string().optional(),
  tipo_receta: z.string().optional(),
});

type RecetaFormData = z.infer<typeof recetaSchema>;

interface Receta {
  id: number;
  nombre: string;
  descripcion: string | null;
  elaboracion: string | null;
  conservacion: string | null;
  regeneracion: string | null;
  vida_util: string | null;
  categoria: string | null;
  porciones: number;
  tiempo_preparacion: number | null;
  es_base: boolean;
  precio_venta: number | null;
  precio_venta_entero: number | null;
  margen_porcentaje: number | null;
  peso_por_racion: number | null;
  iva_porcentaje: number | null;
  tipo_receta: string | null;
}

interface RecetaIngrediente {
  id: number;
  receta_id: number;
  ingrediente_id: number | null;
  ingrediente_nombre: string | null;
  sub_receta_id: number | null;
  sub_receta_nombre: string | null;
  cantidad: number;
  unidad: string;
  merma_porcentaje: number;
  notas: string | null;
  orden: number;
  tipo_envase: string | null;
}

interface CosteIngrediente {
  ingrediente_nombre: string;
  cantidad: number;
  unidad: string;
  merma_porcentaje: number;
  precio_unitario: number | null;
  precio_por_unidad_receta: number | null;
  coste: number;
}

interface CosteReceta {
  coste_total: number;
  coste_porcion: number;
  precio_venta: number | null;
  food_cost_pct: number | null;
  margen_porcentaje: number | null;
  margen_real_pct: number | null;
  precio_venta_sugerido: number;
  ingredientes: CosteIngrediente[];
  iva_porcentaje: number;
  precio_venta_entero: number | null;
  base_imponible: number | null;
  cuota_iva: number | null;
  coste_envase_encargo: number;
  coste_envase_porcion: number;
}

interface Ingrediente {
  id: number;
  nombre: string;
  unidad_base: string;
  categoria: string | null;
  alergenos: string | null;
  precio: number | null;
  proveedor_nombre: string | null;
}

interface Guarnicion {
  id: number;
  nombre: string;
  descripcion: string | null;
}

interface CosteGuarnicion {
  nombre: string;
  coste_total: number;
  porciones: number;
  coste_porcion: number;
  margen_porcentaje: number;
  precio_venta: number | null;
  precio_venta_sugerido: number;
  ingredientes: CosteIngrediente[];
}

interface RecetaGuarnicion {
  id: number;
  receta_id: number;
  guarnicion_id: number;
  guarnicion_nombre: string | null;
}

const ingredienteRecetaSchema = z.object({
  // .optional() es imprescindible: zod v4 rechaza z.any() si la CLAVE NO EXISTE
  // (pasa en la pestaña "Receta base", donde ingrediente_id no se renderiza)
  ingrediente_id: z.any().optional(),
  sub_receta_id: z.any().optional(),
  cantidad: z.any().optional(),
  unidad: z.string().min(1, "Unidad obligatoria"),
  merma_porcentaje: z.any().optional(),
  notas: z.string().optional(),
});

type IngredienteRecetaFormData = z.infer<typeof ingredienteRecetaSchema>;

export default function Recetas() {
  const [recetas, setRecetas] = useState<Receta[]>([]);
  const [ingredientes, setIngredientes] = useState<Ingrediente[]>([]);
  const [showForm, setShowForm] = useState(false);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [selectedReceta, setSelectedReceta] = useState<Receta | null>(null);
  const [recetaIngredientes, setRecetaIngredientes] = useState<RecetaIngrediente[]>([]);
  const [showIngredienteForm, setShowIngredienteForm] = useState(false);
  const [editandoLinea, setEditandoLinea] = useState<RecetaIngrediente | null>(null);
  const [costeReceta, setCosteReceta] = useState<CosteReceta | null>(null);
  const [alergenosReceta, setAlergenosReceta] = useState<string[]>([]);
  const [alergenosMap, setAlergenosMap] = useState<Record<number, string[]>>({});
  const [guarniciones, setGuarniciones] = useState<Guarnicion[]>([]);
  const [recetaGuarniciones, setRecetaGuarniciones] = useState<RecetaGuarnicion[]>([]);
  const [costesGuarniciones, setCostesGuarniciones] = useState<CosteGuarnicion[]>([]);
  const [showGuarnForm, setShowGuarnForm] = useState(false);
  const [recetasBase, setRecetasBase] = useState<Receta[]>([]);
  const [tipoIngrediente, setTipoIngrediente] = useState<"ingrediente" | "receta" | "envase">("ingrediente");
  const [envases, setEnvases] = useState<Ingrediente[]>([]);
  const [tipoEnvase, setTipoEnvase] = useState<"porcion" | "encargo">("porcion");
  const [ingredientesError, setIngredientesError] = useState("");
  const [searchTerm, setSearchTerm] = useState("");
  const [selectedCategoria, setSelectedCategoria] = useState<string | null>(null);
  const [showRecalculo, setShowRecalculo] = useState(false);
  const [recalculoPorciones, setRecalculoPorciones] = useState(1);
  const [recalculoPorcionesOriginales, setRecalculoPorcionesOriginales] = useState(1);
  const [recalcCascada, setRecalcCascada] = useState(true);
  const [recalculoIngredientes, setRecalculoIngredientes] = useState<{
    id: number;
    recetaIngredienteId: number;
    nombre: string;
    cantidadOriginal: number;
    cantidad: number;
    unidad: string;
    merma: number;
    precioUnitario: number | null;
    envase: boolean;
  }[]>([]);

  const categorias = [...new Set(recetas.map(r => r.categoria).filter(Boolean) as string[])].sort();

  const openRecalculo = () => {
    if (!costeReceta || recetaIngredientes.length === 0) return;
    const porcionesOrig = selectedReceta?.porciones ?? 1;
    setRecalculoPorciones(porcionesOrig);
    setRecalculoPorcionesOriginales(porcionesOrig);
    setRecalcCascada(true);
    const costMap = new Map(costeReceta.ingredientes.map(ci => [ci.ingrediente_nombre, ci]));
    setRecalculoIngredientes(
      recetaIngredientes.map((ri, idx) => {
        const nombre = ri.sub_receta_id ? (ri.sub_receta_nombre ?? `Receta #${ri.sub_receta_id}`) : (ri.ingrediente_nombre ?? `Ingrediente #${ri.ingrediente_id}`);
        const costeData = costMap.get(nombre);
        return {
          id: idx,
          recetaIngredienteId: ri.id,
          nombre,
          cantidadOriginal: ri.cantidad,
          cantidad: ri.cantidad,
          unidad: ri.unidad,
          merma: ri.merma_porcentaje,
          precioUnitario: costeData?.precio_por_unidad_receta ?? null,
          envase: ri.tipo_envase != null,
        };
      })
    );
    setShowRecalculo(true);
  };

  const recalculoCosteTotal = recalculoIngredientes.reduce((sum, ci) => {
    if (ci.precioUnitario == null) return sum;
    return sum + (ci.cantidad * ci.precioUnitario) / Math.max(0.01, 1 - ci.merma / 100);
  }, 0);

  const recalculoCostePorcion = recalculoPorciones > 0 ? recalculoCosteTotal / recalculoPorciones : recalculoCosteTotal;

  const recalculoFoodCost = selectedReceta?.precio_venta
    ? (recalculoCostePorcion / selectedReceta.precio_venta) * 100
    : null;

  const recalculoMargen = selectedReceta?.precio_venta
    ? ((selectedReceta.precio_venta - recalculoCostePorcion) / selectedReceta.precio_venta) * 100
    : null;

  const recalculoPrecioSugerido = (() => {
    const margen = selectedReceta?.margen_porcentaje ?? 50;
    return margen < 100 && margen > 0 ? recalculoCostePorcion / (1 - margen / 100) : recalculoCostePorcion * 2;
  })();

  const handleRecalculoCantidadChange = (id: number, nuevaCantidad: number) => {
    const objetivo = recalculoIngredientes.find(ci => ci.id === id);
    const editableLibre =
      !recalcCascada ||
      !objetivo ||
      objetivo.envase ||
      !(objetivo.cantidadOriginal > 0) ||
      !(nuevaCantidad > 0);

    if (editableLibre) {
      // Edición libre (envases nunca disparan la cascada)
      setRecalculoIngredientes(prev =>
        prev.map(ci => ci.id === id ? { ...ci, cantidad: nuevaCantidad } : ci)
      );
      return;
    }

    // Cascada: el factor sale del ORIGINAL del ingrediente editado,
    // el resto de ingredientes y las porciones se recalculan con él
    const factor = nuevaCantidad / objetivo.cantidadOriginal;
    setRecalculoIngredientes(prev =>
      prev.map(ci => {
        if (ci.id === id) return { ...ci, cantidad: nuevaCantidad };
        if (ci.envase) return ci;
        return { ...ci, cantidad: Math.round(ci.cantidadOriginal * factor * 1000) / 1000 };
      })
    );
    setRecalculoPorciones(Math.max(1, Math.round(recalculoPorcionesOriginales * factor)));
  };

  const handleRecalculoPorcionesChange = (nuevasPorciones: number) => {
    if (nuevasPorciones < 1) return;
    const factor = nuevasPorciones / recalculoPorcionesOriginales;
    setRecalculoIngredientes(prev =>
      prev.map(ci =>
        ci.envase
          ? ci // los envases no se recalculan
          : {
              ...ci,
              cantidad: Math.round(ci.cantidadOriginal * factor * 1000) / 1000,
            }
      )
    );
    setRecalculoPorciones(nuevasPorciones);
  };

  const handleAplicarRecalculo = async () => {
    if (!selectedReceta) return;
    const tieneCambios = recalculoPorciones !== selectedReceta.porciones ||
      recalculoIngredientes.some(ci => ci.cantidad !== ci.cantidadOriginal);
    if (!tieneCambios) { setShowRecalculo(false); return; }
    const invalidos = recalculoIngredientes.filter(ci => ci.cantidad <= 0);
    if (invalidos.length > 0) {
      alert(`No se pueden guardar cantidades iguales a 0:\n${invalidos.map(ci => `• ${ci.nombre}: ${ci.cantidad}`).join("\n")}`);
      return;
    }
    if (!confirm(`¿Aplicar cambios a "${selectedReceta.nombre}"?\n${recalculoPorciones !== selectedReceta.porciones ? `• Porciones: ${selectedReceta.porciones} → ${recalculoPorciones}\n` : ""}${recalculoIngredientes.filter(ci => ci.cantidad !== ci.cantidadOriginal).map(ci => `• ${ci.nombre}: ${ci.cantidadOriginal} → ${ci.cantidad} ${ci.unidad}`).join("\n")}`)) return;
    try {
      await invoke("update_receta_completa", {
        recetaId: selectedReceta.id,
        nuevasPorciones: recalculoPorciones,
        ingredientes: recalculoIngredientes.map(ci => ({
          receta_ingrediente_id: ci.recetaIngredienteId,
          nueva_cantidad: ci.cantidad,
        })),
      });
      setShowRecalculo(false);
      const updatedRecetas = await invoke<Receta[]>("get_recetas");
      setRecetas(updatedRecetas);
      const found = updatedRecetas.find(r => r.id === selectedReceta.id);
      if (found) setSelectedReceta(found);
      loadRecetaIngredientes(selectedReceta.id);
      loadCosteReceta(selectedReceta.id);
    } catch (e) {
      alert("Error al guardar: " + e);
    }
  };

  const {
    register,
    handleSubmit,
    reset,
    formState: { errors, isSubmitting },
  } = useForm<RecetaFormData>({
    resolver: zodResolver(recetaSchema),
    defaultValues: { es_base: false, porciones: "1" },
  });

  const {
    register: registerIng,
    control: controlIng,
    handleSubmit: handleSubmitIng,
    reset: resetIng,
    formState: { errors: errorsIng, isSubmitting: isSubmittingIng },
  } = useForm<IngredienteRecetaFormData>({
    resolver: zodResolver(ingredienteRecetaSchema),
    defaultValues: { merma_porcentaje: "0" },
  });

  const loadRecetas = async () => {
    try {
      const data = await invoke<Receta[]>("get_recetas");
      setRecetas(data);
    } catch (e) {
      console.error("Error loading recetas:", e);
    } finally {
      setLoading(false);
    }
  };

  const loadIngredientes = async () => {
    try {
      const data = await invoke<Ingrediente[]>("get_ingredientes");
      setIngredientes(data);
    } catch (e) {
      console.error("Error loading ingredientes:", e);
    }
  };

  const loadEnvases = async () => {
    try {
      const data = await invoke<Ingrediente[]>("get_ingredientes", { tipo: "envase" });
      setEnvases(data);
    } catch (e) {
      console.error("Error loading envases:", e);
    }
  };

  const loadRecetaIngredientes = async (recetaId: number) => {
    try {
      const data = await invoke<RecetaIngrediente[]>("get_receta_ingredientes", { recetaId: recetaId });
      setRecetaIngredientes(data);
      setIngredientesError("");
    } catch (e) {
      console.error("Error loading receta ingredientes:", e);
      setIngredientesError(String(e));
    }
  };

  const loadCosteReceta = async (recetaId: number) => {
    try {
      const data = await invoke<CosteReceta>("get_receta_coste", { recetaId: recetaId });
      setCosteReceta(data);
    } catch (e) {
      console.error("Error loading coste:", e);
    }
  };

  const loadAlergenosReceta = async (recetaId: number) => {
    try {
      const data = await invoke<string[]>("get_receta_alergenos", { recetaId: recetaId });
      setAlergenosReceta(data);
    } catch (e) {
      console.error("Error loading alérgenos:", e);
    }
  };

  useEffect(() => {
    loadRecetas();
    loadIngredientes();
    loadEnvases();
    invoke<Receta[]>("get_recetas_base").then(setRecetasBase).catch(console.error);
    invoke<Guarnicion[]>("get_guarniciones").then(setGuarniciones).catch(console.error);
  }, []);

  useEffect(() => {
    if (recetas.length > 0) {
      let cancelled = false;
      const loadAll = async () => {
        const map: Record<number, string[]> = {};
        for (const r of recetas) {
          if (cancelled) return;
          try {
            const data = await invoke<string[]>("get_receta_alergenos", { recetaId: r.id });
            map[r.id] = data;
          } catch { /* ignore */ }
        }
        if (!cancelled) setAlergenosMap(map);
      };
      const timer = setTimeout(loadAll, 300);
      return () => { cancelled = true; clearTimeout(timer); };
    }
  }, [recetas]);

  useEffect(() => {
    if (selectedReceta) {
      loadRecetaIngredientes(selectedReceta.id);
      loadCosteReceta(selectedReceta.id);
      loadAlergenosReceta(selectedReceta.id);
      // Load guarniciones for this receta
      invoke<RecetaGuarnicion[]>("get_receta_guarniciones", { recetaId: selectedReceta.id })
        .then(setRecetaGuarniciones)
        .catch(console.error);
    }
  }, [selectedReceta]);

  useEffect(() => {
    if (showForm && editingId) {
      const alreadyLoaded = recetaIngredientes.length > 0 && recetaIngredientes[0]?.receta_id === editingId;
      if (!alreadyLoaded) {
        loadRecetaIngredientes(editingId);
        loadCosteReceta(editingId);
      }
    }
  }, [showForm, editingId]);

  useEffect(() => {
    if (recetaGuarniciones.length > 0) {
      const loadAll = async () => {
        const costes: CosteGuarnicion[] = [];
        for (const rg of recetaGuarniciones) {
          try {
            const c = await invoke<CosteGuarnicion>("get_guarnicion_coste", { guarnicionId: rg.guarnicion_id });
            costes.push(c);
          } catch { /* ignore */ }
        }
        setCostesGuarniciones(costes);
      };
      loadAll();
    } else {
      setCostesGuarniciones([]);
    }
  }, [recetaGuarniciones]);

  const onSubmitReceta = async (data: RecetaFormData) => {
    try {
      const input = {
        nombre: data.nombre,
        descripcion: data.descripcion || null,
        elaboracion: data.elaboracion || null,
        conservacion: data.conservacion || null,
        regeneracion: data.regeneracion || null,
        vida_util: data.vida_util || null,
        categoria: data.categoria || null,
        porciones: parseInt(data.porciones) || 1,
        tiempo_preparacion: data.tiempo_preparacion ? parseInt(data.tiempo_preparacion) : null,
        es_base: data.es_base,
        precio_venta: data.precio_venta ? parseFloat(data.precio_venta) : null,
        precio_venta_entero: data.precio_venta_entero ? parseFloat(data.precio_venta_entero) : null,
        margen_porcentaje: data.margen_porcentaje ? parseFloat(data.margen_porcentaje) : null,
        peso_por_racion: data.peso_por_racion ? parseFloat(data.peso_por_racion) : null,
        iva_porcentaje: data.iva_porcentaje ? parseFloat(data.iva_porcentaje) : 10.0,
        tipo_receta: data.tipo_receta || "pedido",
      };
      if (editingId) {
        await invoke("update_receta", { id: editingId, input });
        setShowForm(false);
        setEditingId(null);
        reset();
        await loadRecetas();
        // Actualizar selectedReceta y costeReceta con los datos nuevos
        const updated = (await invoke<Receta[]>("get_recetas")).find(r => r.id === editingId);
        if (updated) {
          setSelectedReceta(updated);
          await loadCosteReceta(updated.id);
        }
      } else {
        const newId = await invoke<number>("create_receta", { input });
        setEditingId(newId);
        loadRecetas();
      }
    } catch (e) {
      console.error("Error saving receta:", e);
    }
  };

  const onSubmitIngrediente = async (data: IngredienteRecetaFormData) => {
    const recetaId = editingId || selectedReceta?.id;
    if (!recetaId) return;
    const ingredienteId = tipoIngrediente === "ingrediente" || tipoIngrediente === "envase" ? Number(data.ingrediente_id) : null;
    const subRecetaId = tipoIngrediente === "receta" ? Number(data.sub_receta_id) : null;
    const cantidad = Number(data.cantidad);
    if (tipoIngrediente === "ingrediente" && (!ingredienteId || ingredienteId === 0)) { alert("Selecciona un ingrediente"); return; }
    if (tipoIngrediente === "envase" && (!ingredienteId || ingredienteId === 0)) { alert("Selecciona un envase"); return; }
    if (tipoIngrediente === "receta" && (!subRecetaId || subRecetaId === 0)) { alert("Selecciona una receta base"); return; }
    if (!cantidad || cantidad <= 0) { alert("Introduce una cantidad válida"); return; }

    if (editandoLinea) {
      try {
        await invoke("update_receta_ingrediente", {
          input: {
            id: editandoLinea.id,
            ingrediente_id: ingredienteId,
            sub_receta_id: subRecetaId,
            cantidad,
            unidad: tipoIngrediente === "receta" ? "ud" : data.unidad,
            merma_porcentaje: Number(data.merma_porcentaje) || 0,
            notas: data.notas || null,
            tipo_envase: tipoIngrediente === "envase" ? tipoEnvase : null,
          },
        });
        setEditandoLinea(null);
        setShowIngredienteForm(false);
        resetIng({ merma_porcentaje: "0" });
        setTipoIngrediente("ingrediente");
        loadRecetaIngredientes(recetaId);
        loadCosteReceta(recetaId);
      } catch (e) {
        console.error("Error updating ingrediente:", e);
        alert("Error: " + e);
      }
      return;
    }

    const input = {
      receta_id: recetaId,
      ingrediente_id: ingredienteId,
      sub_receta_id: subRecetaId,
      cantidad,
      unidad: tipoIngrediente === "receta" ? "ud" : data.unidad,
      merma_porcentaje: Number(data.merma_porcentaje) || 0,
      notas: data.notas || null,
      orden: recetaIngredientes.length,
      tipo_envase: tipoIngrediente === "envase" ? tipoEnvase : null,
    };
    try {
      await invoke("add_receta_ingrediente", { input });
      setShowIngredienteForm(false);
      resetIng({ merma_porcentaje: "0" });
      setTipoIngrediente("ingrediente");
      loadRecetaIngredientes(recetaId);
      loadCosteReceta(recetaId);
    } catch (e) {
      console.error("Error adding ingrediente:", e);
      alert("Error: " + e);
    }
  };

  const handleEdit = (r: Receta) => {
    setEditingId(r.id);
    reset({
      nombre: r.nombre,
      descripcion: r.descripcion ?? "",
      elaboracion: r.elaboracion ?? "",
      conservacion: r.conservacion ?? "",
      regeneracion: r.regeneracion ?? "",
      vida_util: r.vida_util ?? "",
      categoria: r.categoria ?? "",
      porciones: String(r.porciones),
      tiempo_preparacion: r.tiempo_preparacion != null ? String(r.tiempo_preparacion) : "",
      es_base: r.es_base,
      precio_venta: r.precio_venta != null ? String(r.precio_venta) : "",
      precio_venta_entero: r.precio_venta_entero != null ? String(r.precio_venta_entero) : "",
      margen_porcentaje: r.margen_porcentaje != null ? String(r.margen_porcentaje) : "",
      peso_por_racion: r.peso_por_racion != null ? String(r.peso_por_racion) : "",
      iva_porcentaje: r.iva_porcentaje != null ? String(r.iva_porcentaje) : "10",
      tipo_receta: r.tipo_receta ?? "pedido",
    });
    setShowForm(true);
  };

  const handleDelete = async (id: number) => {
    if (!confirm("¿Eliminar este escandallo y todos sus ingredientes?")) return;
    try {
      await invoke("delete_receta", { id });
      if (selectedReceta?.id === id) {
        setSelectedReceta(null);
        setRecetaIngredientes([]);
      }
      loadRecetas();
    } catch (e) {
      console.error("Error deleting receta:", e);
    }
  };

  const abrirEdicionLinea = (ri: RecetaIngrediente) => {
    const tipo = ri.sub_receta_id ? "receta" : ri.tipo_envase ? "envase" : "ingrediente";
    setTipoIngrediente(tipo);
    if (tipo === "envase") setTipoEnvase(ri.tipo_envase === "encargo" ? "encargo" : "porcion");
    resetIng({
      ingrediente_id: ri.ingrediente_id ?? 0,
      sub_receta_id: ri.sub_receta_id ?? 0,
      cantidad: String(ri.cantidad),
      unidad: ri.unidad,
      merma_porcentaje: String(ri.merma_porcentaje),
      notas: ri.notas ?? "",
    });
    setEditandoLinea(ri);
    setShowIngredienteForm(true);
  };

  const handleDeleteIngrediente = async (id: number) => {
    if (!confirm("¿Eliminar este ingrediente del escandallo?")) return;
    const recetaId = editingId || selectedReceta?.id;
    try {
      await invoke("delete_receta_ingrediente", { id });
      if (recetaId) {
        loadRecetaIngredientes(recetaId);
        loadCosteReceta(recetaId);
      }
    } catch (e) {
      console.error("Error deleting ingrediente:", e);
    }
  };

  const handleCancel = () => {
    const currentId = editingId;
    setShowForm(false);
    setEditingId(null);
    reset();
    setRecetaIngredientes([]);
    setCosteReceta(null);
    setShowIngredienteForm(false);
    // If we were editing or just created, go back to detail view
    if (currentId && selectedReceta) {
      loadRecetaIngredientes(selectedReceta.id);
      loadCosteReceta(selectedReceta.id);
    } else if (currentId) {
      // Just created a new recipe — navigate to its detail
      invoke<Receta[]>("get_recetas").then(recetas => {
        const found = recetas.find(r => r.id === currentId);
        if (found) setSelectedReceta(found);
      }).catch(console.error);
    }
  };

  if (showForm) {
    return (
      <div className="p-6">
        <div className="bg-white rounded-lg shadow p-6 mb-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="text-lg font-semibold">
              {editingId ? "Editar Escandallo" : "Nuevo Escandallo"}
            </h3>
            <button onClick={handleCancel} className="text-gray-400 hover:text-gray-600">
              <X size={20} />
            </button>
          </div>
          <form onSubmit={handleSubmit(onSubmitReceta)} className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Nombre *</label>
              <input
                {...register("nombre")}
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
              {errors.nombre && <p className="text-red-500 text-sm mt-1">{errors.nombre.message}</p>}
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Categoría</label>
              <input
                {...register("categoria")}
                placeholder="Ej: Postres, Primer plato..."
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Porciones *</label>
              <input
                type="number"
                min="1"
                {...register("porciones")}
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
              {errors.porciones && <p className="text-red-500 text-sm mt-1">{errors.porciones.message}</p>}
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Tiempo (min)</label>
              <input
                type="number"
                min="0"
                {...register("tiempo_preparacion")}
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div className="md:col-span-2">
              <label className="block text-sm font-medium text-gray-700 mb-1">Elaboración</label>
              <textarea
                {...register("elaboracion")}
                rows={3}
                placeholder="Explicación de cómo se hace el plato"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Conservación</label>
              <input
                {...register("conservacion")}
                placeholder="Ej: Conservar entre 0 y 4 °C"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Regeneración</label>
              <input
                {...register("regeneracion")}
                placeholder="Ej: Calentar 3 min en microondas"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Vida útil</label>
              <input
                {...register("vida_util")}
                placeholder="Ej: Consumir antes de 48h"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Precio venta por porción (€)</label>
              <input
                type="number"
                step="0.01"
                min="0"
                {...register("precio_venta")}
                placeholder="0.00"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Precio venta producto entero (€)</label>
              <input
                type="number"
                step="0.01"
                min="0"
                {...register("precio_venta_entero")}
                placeholder="Solo para encargos"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
              <p className="text-xs text-gray-400 mt-1">Precio del producto completo (ej: tarta entera)</p>
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Margen objetivo mínimo (%)</label>
              <input
                type="number"
                step="0.01"
                min="0"
                max="99"
                {...register("margen_porcentaje")}
                placeholder="Ej: 70"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Peso por ración (g)</label>
              <input
                type="number"
                step="0.01"
                min="0"
                {...register("peso_por_racion")}
                placeholder="Ej: 250"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">IVA (%)</label>
              <select
                {...register("iva_porcentaje")}
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              >
                <option value="10">10% — Comida / Bebida no alcohólica</option>
                <option value="21">21% — Bebida alcohólica / General</option>
                <option value="4">4% — Productos básicos</option>
              </select>
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">Tipo</label>
              <select
                {...register("tipo_receta")}
                className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              >
                <option value="pedido">Pedido (carta)</option>
                <option value="encargo">Encargo (especial)</option>
                <option value="ambos">Ambos</option>
              </select>
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">&nbsp;</label>
              <label className="flex items-center gap-2 h-[42px]">
                <input
                  type="checkbox"
                  {...register("es_base")}
                  className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
                />
                <span className="text-sm font-medium text-gray-700">Escandallo base</span>
              </label>
            </div>
            <div className="md:col-span-2 flex gap-3 justify-end">
              <button
                type="button"
                onClick={handleCancel}
                className="px-4 py-2 border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
              >
                Cancelar
              </button>
              <button
                type="submit"
                disabled={isSubmitting}
                className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50"
              >
                {isSubmitting ? "Guardando..." : editingId ? "Guardar cambios" : "Crear escandallo"}
              </button>
            </div>
          </form>

          {editingId && (
            <div className="border-t border-gray-200 pt-4 mt-4">
            <div className="flex items-center justify-between mb-4">
              <h3 className="text-lg font-semibold">Ingredientes</h3>
              {!showIngredienteForm && (
                <button
                  onClick={() => { resetIng(); setEditandoLinea(null); setShowIngredienteForm(true); }}
                  className="flex items-center gap-2 bg-blue-600 text-white px-4 py-2 rounded-lg hover:bg-blue-700 transition-colors"
                >
                  <Plus size={18} />
                  Añadir Ingrediente
                </button>
              )}
            </div>

            {showIngredienteForm && (
              <div className="bg-white rounded-lg shadow p-6 mb-6">
                <div className="flex items-center justify-between mb-4">
                  <h3 className="text-lg font-semibold">{editandoLinea ? "Editar línea" : "Añadir Ingrediente"}</h3>
                  <button onClick={() => { setShowIngredienteForm(false); setEditandoLinea(null); setTipoIngrediente("ingrediente"); resetIng({ merma_porcentaje: "0" }); }} className="text-gray-400 hover:text-gray-600">
                    <X size={20} />
                  </button>
                </div>
                {!editandoLinea && (
                <div className="flex gap-2 mb-4">
                  <button type="button" onClick={() => setTipoIngrediente("ingrediente")}
                    className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${tipoIngrediente === "ingrediente" ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                    Ingrediente
                  </button>
                  <button type="button" onClick={() => { setTipoIngrediente("receta"); resetIng({ merma_porcentaje: "0", unidad: "ud" }); }}
                    className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${tipoIngrediente === "receta" ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                    Receta base
                  </button>
                  <button type="button" onClick={() => { setTipoIngrediente("envase"); setTipoEnvase("porcion"); resetIng({ merma_porcentaje: "0", unidad: "ud" }); }}
                    className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${tipoIngrediente === "envase" ? "bg-amber-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                    📦 Envase
                  </button>
                </div>
                )}
                <form onSubmit={handleSubmitIng(onSubmitIngrediente)} className="grid grid-cols-1 md:grid-cols-2 gap-4">
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">
                      {tipoIngrediente === "ingrediente" ? "Ingrediente *" : tipoIngrediente === "envase" ? "Envase *" : "Receta base *"}
                    </label>
                    {tipoIngrediente === "ingrediente" ? (
                      <Controller
                        control={controlIng}
                        name="ingrediente_id"
                        rules={{ required: "Selecciona un ingrediente" }}
                        render={({ field }) => (
                          <SearchableSelect
                            options={ingredientes.map(i => ({ value: i.id, label: `${i.nombre} (${i.unidad_base})` }))}
                            value={field.value ? Number(field.value) : 0}
                            onChange={(val) => field.onChange(val)}
                            placeholder="Seleccionar..."
                          />
                        )}
                      />
                    ) : tipoIngrediente === "envase" ? (
                      <Controller
                        control={controlIng}
                        name="ingrediente_id"
                        rules={{ required: "Selecciona un envase" }}
                        render={({ field }) => (
                          <SearchableSelect
                            options={envases.map(i => ({ value: i.id, label: `${i.nombre} (${i.unidad_base}${i.precio ? ` - ${i.precio.toFixed(4)}€` : ''})` }))}
                            value={field.value ? Number(field.value) : 0}
                            onChange={(val) => field.onChange(val)}
                            placeholder="Seleccionar envase..."
                          />
                        )}
                      />
                    ) : (
                      <Controller
                        control={controlIng}
                        name="sub_receta_id"
                        rules={{ required: "Selecciona una receta base" }}
                        render={({ field }) => (
                          <SearchableSelect
                            options={recetasBase.filter(rb => rb.id !== editingId).map(rb => ({ value: rb.id, label: `${rb.nombre} (${rb.porciones} ud.)` }))}
                            value={field.value ? Number(field.value) : 0}
                            onChange={(val) => field.onChange(val)}
                            placeholder="Seleccionar receta base..."
                          />
                        )}
                      />
                    )}
                    {errorsIng.ingrediente_id && <p className="text-red-500 text-sm mt-1">{String(errorsIng.ingrediente_id.message)}</p>}
                    {errorsIng.sub_receta_id && tipoIngrediente === "receta" && <p className="text-red-500 text-sm mt-1">{String(errorsIng.sub_receta_id.message)}</p>}
                    {recetasBase.length === 0 && tipoIngrediente === "receta" && <p className="text-xs text-gray-400 mt-1">No hay recetas marcadas como base</p>}
                    {envases.length === 0 && tipoIngrediente === "envase" && <p className="text-xs text-gray-400 mt-1">No hay envases creados. Ve a Suministros → Envases</p>}
                  </div>
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">Cantidad *</label>
                    <input
                      type="number"
                      step="0.001"
                      {...registerIng("cantidad")}
                      className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                    />
                    {errorsIng.cantidad && <p className="text-red-500 text-sm mt-1">{String(errorsIng.cantidad.message)}</p>}
                  </div>
                  {tipoIngrediente === "envase" && (
                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-1">Tipo de envase *</label>
                      <div className="flex gap-2">
                        <button type="button" onClick={() => setTipoEnvase("porcion")}
                          className={`flex-1 py-2 rounded-lg text-sm font-medium border transition-colors ${tipoEnvase === "porcion" ? "bg-blue-600 text-white border-blue-600" : "bg-white text-gray-700 border-gray-300 hover:border-blue-400"}`}>
                          Porción
                        </button>
                        <button type="button" onClick={() => setTipoEnvase("encargo")}
                          className={`flex-1 py-2 rounded-lg text-sm font-medium border transition-colors ${tipoEnvase === "encargo" ? "bg-amber-600 text-white border-amber-600" : "bg-white text-gray-700 border-gray-300 hover:border-amber-400"}`}>
                          Encargo
                        </button>
                      </div>
                      <p className="text-xs text-gray-400 mt-1">
                        {tipoEnvase === "porcion" ? "Se suma al coste por ración" : "Se suma al coste del producto entero"}
                      </p>
                    </div>
                  )}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">Unidad *</label>
                    <select
                      {...registerIng("unidad")}
                      className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                    >
                      {tipoIngrediente === "receta" ? (
                        <option value="ud">ud</option>
                      ) : (
                        <>
                          <option value="kg">kg</option>
                          <option value="g">g</option>
                          <option value="l">l</option>
                          <option value="ml">ml</option>
                          <option value="ud">ud</option>
                        </>
                      )}
                    </select>
                    {errorsIng.unidad && <p className="text-red-500 text-sm mt-1">{String(errorsIng.unidad.message)}</p>}
                  </div>
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">Merma %</label>
                    <input
                      type="number"
                      step="0.01"
                      min="0"
                      max="100"
                      {...registerIng("merma_porcentaje")}
                      className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                    />
                  </div>
                  <div className="md:col-span-2">
                    <label className="block text-sm font-medium text-gray-700 mb-1">Notas</label>
                    <input
                      {...registerIng("notas")}
                      className="w-full border border-gray-300 rounded-lg px-3 py-2 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                    />
                  </div>
                  <div className="md:col-span-2 flex gap-3 justify-end">
                    <button
                      type="button"
                      onClick={() => { setShowIngredienteForm(false); setEditandoLinea(null); }}
                      className="px-4 py-2 border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors"
                    >
                      Cancelar
                    </button>
                    <button
                      type="submit"
                      disabled={isSubmittingIng}
                      className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50"
                    >
                      {isSubmittingIng ? "Guardando..." : editandoLinea ? "Guardar cambios" : "Añadir"}
                    </button>
                  </div>
                </form>
              </div>
            )}

            <div className="bg-white rounded-lg shadow overflow-hidden mb-6">
              {ingredientesError && (
                <div className="p-3 bg-red-50 border-b border-red-200 text-red-700 text-sm">
                  Error cargando ingredientes: {ingredientesError}
                </div>
              )}
              {recetaIngredientes.length === 0 ? (
                <div className="p-6 text-center text-gray-500">
                  {ingredientesError ? "Error al cargar ingredientes" : "No hay ingredientes. Añade el primero."}
                </div>
              ) : (
                <table className="w-full">
                  <thead className="bg-gray-50 border-b border-gray-200">
                    <tr>
                      <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Ingrediente</th>
                      <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Cantidad</th>
                      <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Unidad</th>
                      <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Merma %</th>
                      <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Notas</th>
                      <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Acciones</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-gray-200">
                    {recetaIngredientes.map((ri) => (
                      <tr key={ri.id} className="hover:bg-gray-50">
                        <td className="px-4 py-3 text-sm font-medium text-gray-800">
                          {ri.sub_receta_id ? (
                            <span className="flex items-center gap-1.5">
                              <span className="bg-amber-100 text-amber-700 text-xs px-1.5 py-0.5 rounded font-semibold">RECETA</span>
                              {ri.sub_receta_nombre ?? `Receta #${ri.sub_receta_id}`}
                            </span>
                          ) : (
                            ri.ingrediente_nombre ?? "—"
                          )}
                        </td>
                        <td className="px-4 py-3 text-sm text-gray-600 text-right">{ri.cantidad}</td>
                        <td className="px-4 py-3 text-sm text-gray-600">{ri.unidad}</td>
                        <td className="px-4 py-3 text-sm text-gray-600 text-right">{ri.merma_porcentaje}%</td>
                        <td className="px-4 py-3 text-sm text-gray-600">{ri.notas ?? "-"}</td>
                        <td className="px-4 py-3 text-sm text-right">
                          <button
                            onClick={() => abrirEdicionLinea(ri)}
                            className="text-blue-600 hover:text-blue-800 mr-3"
                            title="Editar línea"
                          >
                            <Pencil size={16} />
                          </button>
                          <button
                            onClick={() => handleDeleteIngrediente(ri.id)}
                            className="text-red-600 hover:text-red-800"
                            title="Eliminar línea"
                          >
                            <Trash2 size={16} />
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          </div>
          )}
        </div>
      </div>
    );
  }

  if (selectedReceta) {
    return (
      <div className="p-6">
        <div className="flex items-center gap-3 mb-6">
          <button
            onClick={() => {
              setSelectedReceta(null);
              setRecetaIngredientes([]);
            }}
            className="text-gray-500 hover:text-gray-700"
          >
            <ChevronLeft size={24} />
          </button>
          <div className="flex-1">
            <h2 className="text-2xl font-bold text-gray-800">{selectedReceta.nombre}</h2>
            <p className="text-sm text-gray-500">
              {selectedReceta.categoria ?? "Sin categoría"} · {selectedReceta.porciones} porciones
              {selectedReceta.tiempo_preparacion && ` · ${selectedReceta.tiempo_preparacion} min`}
              {selectedReceta.peso_por_racion && ` · ${selectedReceta.peso_por_racion} g/ración`}
              {selectedReceta.es_base && " · Receta base"}
            </p>
          </div>
          <div className="flex gap-2">
            <button
              onClick={openRecalculo}
              disabled={!costeReceta}
              className="flex items-center gap-2 bg-green-600 text-white px-4 py-2 rounded-lg hover:bg-green-700 transition-colors text-sm disabled:opacity-40"
            >
              🧮 Recalcular
            </button>
            <button
              onClick={() => handleEdit(selectedReceta)}
              className="flex items-center gap-2 bg-blue-600 text-white px-4 py-2 rounded-lg hover:bg-blue-700 transition-colors text-sm"
            >
              <Pencil size={16} />
              Editar
            </button>
            <button
              onClick={() => handleDelete(selectedReceta.id)}
              className="flex items-center gap-2 bg-red-600 text-white px-4 py-2 rounded-lg hover:bg-red-700 transition-colors text-sm"
            >
              <Trash2 size={16} />
              Eliminar
            </button>
          </div>
        </div>

        {selectedReceta.descripcion && (
          <p className="text-gray-600 mb-4">{selectedReceta.descripcion}</p>
        )}

        {alergenosReceta.length > 0 && (
          <div className="mb-4">
            <p className="text-sm font-medium text-gray-500 mb-2">Alérgenos del escandallo:</p>
            <div className="flex flex-wrap gap-2">
              {alergenosReceta.map((a) => (
                <span key={a} className={`px-3 py-1 rounded-full text-sm font-medium ${getAlergenoColor(a)}`}>
                  {getAlergenoLabel(a)}
                </span>
              ))}
            </div>
          </div>
        )}

        {costeReceta && (
          <>
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-lg font-semibold">Costes</h3>
              <button
                onClick={() => {
                  exportRecetaPDF({
                    nombre: selectedReceta.nombre,
                    descripcion: selectedReceta.descripcion,
                    categoria: selectedReceta.categoria,
                    porciones: selectedReceta.porciones,
                    tiempo_preparacion: selectedReceta.tiempo_preparacion,
                    precio_venta: selectedReceta.precio_venta,
                    margen_porcentaje: selectedReceta.margen_porcentaje,
                    peso_por_racion: selectedReceta.peso_por_racion,
                    ingredientes: costeReceta.ingredientes,
                    alergenos: alergenosReceta,
                    coste_total: costeReceta.coste_total,
                    coste_porcion: costeReceta.coste_porcion,
                    food_cost_pct: costeReceta.food_cost_pct,
                    margen_real_pct: costeReceta.margen_real_pct,
                    guarniciones: costesGuarniciones.map(g => ({
                      nombre: g.nombre,
                      coste_total: g.coste_total,
                      ingredientes: g.ingredientes,
                    })),
                    iva_porcentaje: costeReceta.iva_porcentaje,
                    base_imponible: costeReceta.base_imponible,
                    cuota_iva: costeReceta.cuota_iva,
                  });
                }}
                className="flex items-center gap-2 bg-red-600 text-white px-3 py-1.5 rounded-lg hover:bg-red-700 transition-colors text-sm"
              >
                <FileText size={16} />
                Exportar PDF
              </button>
              <button
                onClick={() => {
                  if (selectedReceta.regeneracion) {
                    exportEtiquetaRegeneracionPDF(selectedReceta.regeneracion, `etiqueta_regeneracion_${selectedReceta.nombre.replace(/\s+/g, "_")}.pdf`);
                  }
                }}
                disabled={!selectedReceta.regeneracion}
                title={selectedReceta.regeneracion ? "Generar etiqueta con el texto de regeneración del escandallo" : "Sin regeneración definida en el escandallo"}
                className="flex items-center gap-2 border border-blue-500 text-blue-600 px-3 py-1.5 rounded-lg hover:bg-blue-50 transition-colors text-sm disabled:opacity-40 disabled:cursor-not-allowed"
              >
                <RefreshCw size={16} />
                Etiqueta regeneración
              </button>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-4 gap-4 mb-4">
              <div className="bg-white rounded-lg shadow p-4">
                <p className="text-sm text-gray-500">Coste total</p>
                <p className="text-2xl font-bold text-slate-800">{costeReceta.coste_total.toFixed(2)} €</p>
              </div>
              <div className="bg-white rounded-lg shadow p-4">
                <p className="text-sm text-gray-500">Coste por porción</p>
                {(() => {
                  const costeGuarnPorcion = costesGuarniciones.reduce((s, c) => s + c.coste_porcion, 0);
                  const costePorcComb = costeReceta.coste_porcion + costeGuarnPorcion;
                  const envasePorcion = costeReceta.coste_envase_porcion || 0;
                  return (
                    <>
                      <p className="text-2xl font-bold text-slate-800">{costePorcComb.toFixed(2)} €</p>
                      {envasePorcion > 0 && (
                        <p className="text-xs text-amber-600">Sin envase: {(costePorcComb - envasePorcion).toFixed(2)}€ + Envase: {envasePorcion.toFixed(2)}€</p>
                      )}
                      {costeGuarnPorcion > 0 && <p className="text-xs text-gray-400">Receta: {costeReceta.coste_porcion.toFixed(2)}€ + Guarn.: {costeGuarnPorcion.toFixed(2)}€</p>}
                    </>
                  );
                })()}
              </div>
              {costeReceta.food_cost_pct != null && (
                <div className="bg-white rounded-lg shadow p-4">
                  <p className="text-sm text-gray-500">Coste de preparación</p>
                  {(() => {
                    const costeGuarnPorcion = costesGuarniciones.reduce((s, c) => s + c.coste_porcion, 0);
                    const costePorcComb = costeReceta.coste_porcion + costeGuarnPorcion;
                    const baseImponible = costeReceta.base_imponible ?? costeReceta.precio_venta ?? 0;
                    const foodCostComb = baseImponible > 0 ? (costePorcComb / baseImponible) * 100 : null;
                    return (
                      <>
                        {foodCostComb != null ? (
                          <>
                            <p className={`text-2xl font-bold ${foodCostComb < 30 ? "text-green-600" : foodCostComb <= 35 ? "text-yellow-500" : "text-red-600"}`}>
                              {foodCostComb.toFixed(1)}%
                            </p>
                            {costeGuarnPorcion > 0 && <p className="text-xs text-gray-400">Sin guarnición: {costeReceta.food_cost_pct.toFixed(1)}%</p>}
                          </>
                        ) : (
                          <p className="text-2xl font-bold text-gray-400">—</p>
                        )}
                        <p className="text-xs text-gray-400">Base: {baseImponible.toFixed(2)} €/porción</p>
                      </>
                    );
                  })()}
                </div>
              )}
              {costeReceta.margen_real_pct != null && (
                <div className="bg-white rounded-lg shadow p-4">
                  <p className="text-sm text-gray-500">Margen real actual</p>
                  <p className={`text-2xl font-bold ${
                    costeReceta.margen_real_pct >= 70 ? "text-green-600" :
                    costeReceta.margen_real_pct >= 60 ? "text-yellow-500" :
                    "text-red-600"
                  }`}>
                    {costeReceta.margen_real_pct.toFixed(1)}%
                  </p>
                  {costeReceta.margen_porcentaje != null && (
                    <p className="text-xs text-gray-400">Objetivo mínimo: {costeReceta.margen_porcentaje}%</p>
                  )}
                </div>
              )}
            </div>

            <div className="bg-white rounded-lg shadow p-4 mb-4">
              <p className="text-sm text-gray-500 mb-1">Precio mínimo sugerido/porción (margen {costeReceta.margen_porcentaje ?? 50}%)</p>
              {(() => {
                const costeGuarnPorcion = costesGuarniciones.reduce((s, c) => s + c.coste_porcion, 0);
                const costePorcionComb = costeReceta.coste_porcion + costeGuarnPorcion;
                const margen = costeReceta.margen_porcentaje ?? 50;
                const baseSugerida = margen < 100 && margen > 0 ? costePorcionComb / (1 - margen / 100) : costePorcionComb * 2;
                const iva = costeReceta.iva_porcentaje;
                const precioSugerido = baseSugerida * (1 + iva / 100);
                return (
                  <>
                    <p className="text-xs text-gray-400 mb-1">
                      Coste/porción: {costeReceta.coste_porcion.toFixed(2)}€
                      {costeGuarnPorcion > 0 && ` + ${costeGuarnPorcion.toFixed(2)}€ guarn. = ${costePorcionComb.toFixed(2)}€`}
                    </p>
                    <p className="text-2xl font-bold text-blue-600">{precioSugerido.toFixed(2)} €</p>
                    <p className="text-xs text-gray-400">Base: {baseSugerida.toFixed(2)}€ + IVA {iva}%: {(baseSugerida * iva / 100).toFixed(2)}€</p>
                  </>
                );
              })()}
            </div>

            {costeReceta.precio_venta != null && costeReceta.base_imponible != null && (
              <div className="bg-white rounded-lg shadow p-4 mb-4">
                <p className="text-sm text-gray-500 mb-2">Desglose IVA (precio actual)</p>
                <div className="grid grid-cols-3 gap-2 text-center">
                  <div className="bg-gray-50 rounded-lg p-2">
                    <p className="text-xs text-gray-500">Base imponible</p>
                    <p className="text-lg font-bold text-gray-800">{costeReceta.base_imponible.toFixed(2)} €</p>
                  </div>
                  <div className="bg-gray-50 rounded-lg p-2">
                    <p className="text-xs text-gray-500">IVA ({costeReceta.iva_porcentaje}%)</p>
                    <p className="text-lg font-bold text-orange-600">{costeReceta.cuota_iva?.toFixed(2)} €</p>
                  </div>
                  <div className="bg-blue-50 rounded-lg p-2">
                    <p className="text-xs text-gray-500">Precio final</p>
                    <p className="text-lg font-bold text-blue-700">{costeReceta.precio_venta.toFixed(2)} €</p>
                  </div>
                </div>
              </div>
            )}

            {(selectedReceta?.tipo_receta === "encargo" || selectedReceta?.tipo_receta === "ambos") && (
              <div className="bg-white rounded-lg shadow p-4 mb-4 border-2 border-amber-200">
                <p className="text-sm font-semibold text-amber-800 mb-2">📦 Producto entero (para encargos)</p>
                {(() => {
                  const margen = costeReceta.margen_porcentaje ?? 50;
                  const iva = costeReceta.iva_porcentaje;
                  const baseSugerida = margen < 100 && margen > 0 ? costeReceta.coste_total / (1 - margen / 100) : costeReceta.coste_total * 2;
                  const precioSugerido = baseSugerida * (1 + iva / 100);
                  const precioEntero = costeReceta.precio_venta_entero;
                  const costeEncargoTotal = costeReceta.coste_total + costeReceta.coste_envase_encargo;
                  const baseImponibleEntero = precioEntero != null ? precioEntero / (1 + iva / 100) : null;
                  const margenEntero = baseImponibleEntero != null && baseImponibleEntero > 0
                    ? ((baseImponibleEntero - costeEncargoTotal) / baseImponibleEntero) * 100
                    : null;
                  return (
                    <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-center">
                      <div className="bg-amber-50 rounded-lg p-2">
                        <p className="text-xs text-gray-500">Coste total</p>
                        <p className="text-lg font-bold text-gray-800">{costeReceta.coste_total.toFixed(2)} €</p>
                        {costeReceta.coste_envase_encargo > 0 && (
                          <p className="text-[10px] text-amber-600">+ {costeReceta.coste_envase_encargo.toFixed(2)} € envase</p>
                        )}
                      </div>
                      <div className="bg-amber-50 rounded-lg p-2">
                        <p className="text-xs text-gray-500">Porciones</p>
                        <p className="text-lg font-bold text-gray-800">{selectedReceta?.porciones ?? "—"}</p>
                      </div>
                      <div className="bg-amber-50 rounded-lg p-2">
                        <p className="text-xs text-gray-500">Precio venta entero</p>
                        {precioEntero != null ? (
                          <>
                            <p className="text-lg font-bold text-amber-700">{precioEntero.toFixed(2)} €</p>
                            <p className="text-[10px] text-gray-400">Base: {baseImponibleEntero?.toFixed(2)} € + IVA {iva}%</p>
                          </>
                        ) : (
                          <>
                            <p className="text-lg font-bold text-blue-600">{precioSugerido.toFixed(2)} €</p>
                            <p className="text-[10px] text-gray-400">sugerido (margen {margen}%)</p>
                          </>
                        )}
                      </div>
                      <div className="bg-amber-50 rounded-lg p-2">
                        <p className="text-xs text-gray-500">Margen entero</p>
                        {margenEntero != null ? (
                          <p className="text-lg font-bold text-gray-800">{margenEntero.toFixed(1)}%</p>
                        ) : (
                          <p className="text-lg font-bold text-blue-600">{margen}%</p>
                        )}
                      </div>
                    </div>
                  );
                })()}
              </div>
            )}

            <div className="bg-white rounded-lg shadow overflow-hidden">
              <table className="w-full">
                <thead className="bg-gray-50 border-b border-gray-200">
                  <tr>
                    <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Ingrediente</th>
                    <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Cantidad</th>
                    <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Unidad</th>
                    <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Precio/ud</th>
                    <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Merma</th>
                    <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Coste</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-gray-200">
                  {costeReceta.ingredientes.map((ci, idx) => (
                    <tr key={idx} className="hover:bg-gray-50">
                      <td className="px-4 py-3 text-sm font-medium text-gray-800">{ci.ingrediente_nombre}</td>
                      <td className="px-4 py-3 text-sm text-gray-600 text-right">{ci.cantidad}</td>
                      <td className="px-4 py-3 text-sm text-gray-600">{ci.unidad}</td>
                      <td className="px-4 py-3 text-sm text-gray-600 text-right">
                        {ci.precio_por_unidad_receta != null ? `${ci.precio_por_unidad_receta.toFixed(2)} €` : <span className="text-red-400">Sin precio</span>}
                      </td>
                      <td className="px-4 py-3 text-sm text-gray-600 text-right">{ci.merma_porcentaje}%</td>
                      <td className="px-4 py-3 text-sm text-gray-800 text-right font-medium">{ci.coste.toFixed(2)} €</td>
                    </tr>
                  ))}
                </tbody>
                <tfoot className="bg-gray-50 border-t border-gray-200">
                  <tr>
                    <td colSpan={5} className="px-4 py-3 text-sm font-semibold text-gray-800 text-right">Total</td>
                    <td className="px-4 py-3 text-sm font-bold text-gray-800 text-right">{costeReceta.coste_total.toFixed(2)} €</td>
                  </tr>
                  {(() => {
                    const costesPorcion = costesGuarniciones.map(cg => cg.coste_porcion);
                    const costeGuarnPorcion = costesPorcion.reduce((s, c) => s + c, 0);
                    if (costeGuarnPorcion === 0) return null;
                    return (
                      <>
                        {costesGuarniciones.map((cg, i) => (
                          <tr key={i} className="bg-amber-50">
                            <td colSpan={4} className="px-4 py-2 text-sm text-amber-800 text-right">+ {cg.nombre} (1 ración)</td>
                            <td className="px-4 py-2 text-sm text-amber-800 text-right">→</td>
                            <td className="px-4 py-2 text-sm font-medium text-amber-800 text-right">{cg.coste_porcion.toFixed(2)} €</td>
                          </tr>
                        ))}
                        <tr className="bg-blue-50 border-t-2 border-blue-200">
                          <td colSpan={5} className="px-4 py-3 text-sm font-semibold text-blue-800 text-right">Total porción</td>
                          <td className="px-4 py-3 text-sm font-bold text-blue-800 text-right">{(costeReceta.coste_total + costeGuarnPorcion).toFixed(2)} €</td>
                        </tr>
                      </>
                    );
                  })()}
                </tfoot>
              </table>
            </div>
          </>
        )}

        {/* Guarniciones */}
        <div className="mt-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="text-lg font-semibold">Guarniciones</h3>
            {!showGuarnForm && (
              <button
                onClick={() => setShowGuarnForm(true)}
                className="flex items-center gap-2 bg-amber-600 text-white px-4 py-2 rounded-lg hover:bg-amber-700 transition-colors"
              >
                <Plus size={18} />
                Añadir Guarnición
              </button>
            )}
          </div>

          {showGuarnForm && (
            <div className="bg-white rounded-lg shadow p-4 mb-4">
              <div className="flex items-center justify-between mb-3">
                <h4 className="text-sm font-semibold">Seleccionar guarnición</h4>
                <button onClick={() => setShowGuarnForm(false)} className="text-gray-400 hover:text-gray-600"><X size={18} /></button>
              </div>
              <div className="grid grid-cols-2 md:grid-cols-3 gap-2">
                {guarniciones
                  .filter(g => !recetaGuarniciones.some(rg => rg.guarnicion_id === g.id))
                  .map(g => (
                    <button
                      key={g.id}
                      onClick={async () => {
                        try {
                          await invoke("add_receta_guarnicion", { input: { receta_id: selectedReceta.id, guarnicion_id: g.id } });
                          setShowGuarnForm(false);
                          setRecetaGuarniciones(await invoke("get_receta_guarniciones", { recetaId: selectedReceta.id }));
                        } catch (e) { alert("Error: " + e); }
                      }}
                      className="text-left p-3 border border-gray-200 rounded-lg hover:bg-amber-50 hover:border-amber-300 transition-colors"
                    >
                      <p className="text-sm font-medium text-gray-800">{g.nombre}</p>
                      {g.descripcion && <p className="text-xs text-gray-500 mt-0.5">{g.descripcion}</p>}
                    </button>
                  ))}
                {guarniciones.filter(g => !recetaGuarniciones.some(rg => rg.guarnicion_id === g.id)).length === 0 && (
                  <p className="text-sm text-gray-500 col-span-full">Todas las guarniciones ya están añadidas</p>
                )}
              </div>
            </div>
          )}

          {recetaGuarniciones.length > 0 && costesGuarniciones.length > 0 && (
            <div className="space-y-3">
              {recetaGuarniciones.map((rg, idx) => {
                const coste = costesGuarniciones[idx];
                if (!coste) return null;
                return (
                  <div key={rg.id} className="bg-white rounded-lg shadow overflow-hidden">
                    <div className="bg-amber-50 border-b border-amber-200 px-4 py-3 flex items-center justify-between">
                      <div>
                        <span className="font-semibold text-gray-800">+ {rg.guarnicion_nombre}</span>
                        <span className="text-sm text-gray-500 ml-3">1 ración: {coste.coste_porcion.toFixed(2)} €</span>
                      </div>
                      <div className="flex items-center gap-3">
                        <span className="text-sm font-medium text-gray-800">Combinado: {(costeReceta ? costeReceta.coste_porcion + coste.coste_porcion : coste.coste_porcion).toFixed(2)} €/porción</span>
                        <button
                          onClick={async () => {
                            if (!confirm("¿Eliminar esta guarnición de la receta?")) return;
                            try {
                              await invoke("delete_receta_guarnicion", { id: rg.id });
                              setRecetaGuarniciones(await invoke("get_receta_guarniciones", { recetaId: selectedReceta.id }));
                            } catch (e) { alert("Error: " + e); }
                          }}
                          className="text-red-600 hover:text-red-800"
                        >
                          <Trash2 size={16} />
                        </button>
                      </div>
                    </div>
                    <table className="w-full">
                      <thead className="bg-gray-50 border-b border-gray-200">
                        <tr>
                          <th className="text-left px-4 py-2 text-xs font-medium text-gray-500">Ingrediente</th>
                          <th className="text-right px-4 py-2 text-xs font-medium text-gray-500">Cantidad</th>
                          <th className="text-left px-4 py-2 text-xs font-medium text-gray-500">Unidad</th>
                          <th className="text-right px-4 py-2 text-xs font-medium text-gray-500">Precio/ud</th>
                          <th className="text-right px-4 py-2 text-xs font-medium text-gray-500">Coste</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-gray-100">
                        {coste.ingredientes.map((ci, i) => (
                          <tr key={i} className="hover:bg-gray-50">
                            <td className="px-4 py-2 text-sm text-gray-800">{ci.ingrediente_nombre}</td>
                            <td className="px-4 py-2 text-sm text-gray-600 text-right">{ci.cantidad}</td>
                            <td className="px-4 py-2 text-sm text-gray-600">{ci.unidad}</td>
                            <td className="px-4 py-2 text-sm text-gray-600 text-right">{ci.precio_por_unidad_receta?.toFixed(2) ?? "-"} €</td>
                            <td className="px-4 py-2 text-sm text-gray-800 text-right font-medium">{ci.coste.toFixed(2)} €</td>
                          </tr>
                        ))}
                      </tbody>
                      <tfoot className="bg-amber-50 border-t border-amber-200">
                        <tr>
                          <td colSpan={4} className="px-4 py-2 text-sm font-semibold text-right">1 ración</td>
                          <td className="px-4 py-2 text-sm font-bold text-right">{coste.coste_porcion.toFixed(2)} €</td>
                        </tr>
                      </tfoot>
                    </table>
                  </div>
                );
              })}
              {costeReceta && (
                <div className="bg-blue-50 rounded-lg p-4 border border-blue-200">
                  <div className="flex justify-between items-center">
                    <span className="text-sm font-medium text-gray-700">Coste escandallo + guarniciones (porción)</span>
                    <span className="text-xl font-bold text-blue-700">
                      {costeReceta.coste_porcion.toFixed(2)} + {costesGuarniciones.reduce((s, c) => s + c.coste_porcion, 0).toFixed(2)} = {(costeReceta.coste_porcion + costesGuarniciones.reduce((s, c) => s + c.coste_porcion, 0)).toFixed(2)} €
                    </span>
                  </div>
                </div>
              )}
            </div>
          )}
          {recetaGuarniciones.length === 0 && (
            <p className="text-sm text-gray-500">No hay guarniciones asociadas a este escandallo</p>
          )}
        </div>

        {/* Modal Recálculo */}
        {showRecalculo && (
          <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
            <div className="bg-white rounded-xl shadow-2xl w-full max-w-3xl max-h-[90vh] flex flex-col">
              <div className="flex items-center justify-between px-6 py-4 border-b">
                <h2 className="text-lg font-semibold">🧮 Recálculo: {selectedReceta.nombre}</h2>
                <button onClick={() => setShowRecalculo(false)} className="p-1 hover:bg-gray-100 rounded-lg"><X size={20} /></button>
              </div>
              <div className="flex-1 overflow-auto p-6 space-y-6">
                <div className="bg-blue-50 rounded-lg p-4 border border-blue-200">
                  <div className="flex items-center gap-4">
                    <label className="text-sm font-medium text-gray-700">Porciones originales:</label>
                    <span className="font-bold text-gray-800">{selectedReceta.porciones}</span>
                    <span className="text-gray-400">→</span>
                    <label className="text-sm font-medium text-gray-700">Nuevas porciones:</label>
                    <input
                      type="number"
                      min="1"
                      value={recalculoPorciones}
                      onChange={(e) => handleRecalculoPorcionesChange(parseInt(e.target.value) || 1)}
                      className="w-24 border border-gray-300 rounded-lg px-3 py-2 text-center font-bold focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                    />
                    {recalculoPorciones !== selectedReceta.porciones && (
                      <span className="text-sm text-blue-600 font-medium">
                        (×{(recalculoPorciones / recalculoPorcionesOriginales).toFixed(2)})
                      </span>
                    )}
                  </div>
                  <label className="flex items-center gap-2 mt-3 text-sm text-gray-700 cursor-pointer select-none w-fit">
                    <input
                      type="checkbox"
                      checked={recalcCascada}
                      onChange={(e) => setRecalcCascada(e.target.checked)}
                      className="rounded"
                    />
                    Al cambiar un ingrediente, recalcular el resto de ingredientes y las porciones
                  </label>
                  <p className="text-xs text-gray-400 mt-1">
                    Los envases nunca se recalculan. Ej.: 1 L de leche y 4 huevos para 15 raciones → pon 2 L y huevos pasa a 8, raciones a 30.
                  </p>
                </div>
                <div className="bg-white rounded-lg border overflow-hidden">
                  <table className="w-full">
                    <thead className="bg-gray-50 border-b">
                      <tr>
                        <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Ingrediente</th>
                        <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Cant. Original</th>
                        <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Nueva Cant.</th>
                        <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Unidad</th>
                        <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Merma</th>
                        <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Precio/ud</th>
                        <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Coste</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y">
                      {recalculoIngredientes.map((ci) => {
                        const coste = ci.precioUnitario != null ? (ci.cantidad * ci.precioUnitario) / Math.max(0.01, 1 - ci.merma / 100) : 0;
                        return (
                          <tr key={ci.id} className="hover:bg-gray-50">
                            <td className="px-4 py-3 text-sm font-medium text-gray-800">{ci.nombre}</td>
                            <td className="px-4 py-3 text-sm text-gray-500 text-right">{ci.cantidadOriginal}</td>
                            <td className="px-4 py-3 text-right">
                              <input type="number" step="0.001" min="0" value={ci.cantidad}
                                onChange={(e) => handleRecalculoCantidadChange(ci.id, parseFloat(e.target.value) || 0)}
                                className="w-28 border border-gray-300 rounded-lg px-2 py-1.5 text-sm text-right focus:ring-2 focus:ring-green-500 focus:border-transparent" />
                            </td>
                            <td className="px-4 py-3 text-sm text-gray-600">{ci.unidad}</td>
                            <td className="px-4 py-3 text-sm text-gray-600 text-right">{ci.merma}%</td>
                            <td className="px-4 py-3 text-sm text-gray-600 text-right">
                              {ci.precioUnitario != null ? `${ci.precioUnitario.toFixed(4)} €` : <span className="text-red-400">Sin precio</span>}
                            </td>
                            <td className="px-4 py-3 text-sm text-gray-800 text-right font-medium">
                              {ci.precioUnitario != null ? `${coste.toFixed(2)} €` : "—"}
                            </td>
                          </tr>
                        );
                      })}
                    </tbody>
                    <tfoot className="bg-gray-50 border-t">
                      <tr>
                        <td colSpan={6} className="px-4 py-3 text-sm font-semibold text-gray-800 text-right">Coste total</td>
                        <td className="px-4 py-3 text-sm font-bold text-gray-800 text-right">{recalculoCosteTotal.toFixed(2)} €</td>
                      </tr>
                    </tfoot>
                  </table>
                </div>
                <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                  <div className="bg-white rounded-lg border p-4">
                    <p className="text-xs text-gray-500 mb-1">Coste/porción</p>
                    <p className="text-xl font-bold text-gray-800">{recalculoCostePorcion.toFixed(2)} €</p>
                    {recalculoPorciones !== recalculoPorcionesOriginales && (
                      <p className="text-xs text-gray-400 mt-1">Original: {costeReceta?.coste_porcion.toFixed(2)} €</p>
                    )}
                  </div>
                  {recalculoFoodCost != null && (
                    <div className="bg-white rounded-lg border p-4">
                      <p className="text-xs text-gray-500 mb-1">Food Cost</p>
                      <p className={`text-xl font-bold ${recalculoFoodCost < 30 ? "text-green-600" : recalculoFoodCost <= 35 ? "text-yellow-500" : "text-red-600"}`}>
                        {recalculoFoodCost.toFixed(1)}%
                      </p>
                      {costeReceta?.food_cost_pct != null && (
                        <p className="text-xs text-gray-400 mt-1">Original: {costeReceta.food_cost_pct.toFixed(1)}%</p>
                      )}
                    </div>
                  )}
                  {recalculoMargen != null && (
                    <div className="bg-white rounded-lg border p-4">
                      <p className="text-xs text-gray-500 mb-1">Margen real</p>
                      <p className={`text-xl font-bold ${recalculoMargen >= 70 ? "text-green-600" : recalculoMargen >= 60 ? "text-yellow-500" : "text-red-600"}`}>
                        {recalculoMargen.toFixed(1)}%
                      </p>
                    </div>
                  )}
                  <div className="bg-white rounded-lg border p-4">
                    <p className="text-xs text-gray-500 mb-1">Precio sugerido</p>
                    <p className="text-xl font-bold text-blue-600">{recalculoPrecioSugerido.toFixed(2)} €</p>
                    {selectedReceta.precio_venta != null && (
                      <p className="text-xs text-gray-400 mt-1">Actual: {selectedReceta.precio_venta.toFixed(2)} €</p>
                    )}
                  </div>
                </div>
              </div>
            <div className="flex justify-between px-6 py-4 border-t bg-gray-50 rounded-b-xl">
              <button onClick={() => setShowRecalculo(false)}
                className="px-4 py-2 bg-gray-600 text-white rounded-lg hover:bg-gray-700 transition-colors">
                Cerrar
              </button>
              <button onClick={handleAplicarRecalculo}
                className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors font-medium">
                Aplicar cambios
              </button>
            </div>
            </div>
          </div>
        )}
      </div>
    );
  }

  return (
    <div className="p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-2xl font-bold text-gray-800">Escandallos</h2>
        <button
          onClick={() => {
            setEditingId(null);
            reset();
            setShowForm(true);
          }}
          className="flex items-center gap-2 bg-blue-600 text-white px-4 py-2 rounded-lg hover:bg-blue-700 transition-colors"
        >
          <Plus size={18} />
          Nuevo Escandallo
        </button>
      </div>

      <div className="bg-white rounded-lg shadow overflow-hidden">
        {loading ? (
          <div className="p-6 text-center text-gray-500">Cargando...</div>
        ) : recetas.length === 0 ? (
          <div className="p-6 text-center text-gray-500">No hay escandallos registrados</div>
        ) : (
          <>
            <div className="p-4 border-b space-y-3">
              <SearchBar value={searchTerm} onChange={setSearchTerm} placeholder="Buscar escandallo..." />
              {categorias.length > 0 && (
                <div className="flex gap-2 flex-wrap">
                  <button onClick={() => setSelectedCategoria(null)}
                    className={`px-3 py-1 rounded-full text-xs font-medium transition-colors ${selectedCategoria === null ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                    Todos
                  </button>
                  {categorias.map(cat => (
                    <button key={cat} onClick={() => setSelectedCategoria(selectedCategoria === cat ? null : cat)}
                      className={`px-3 py-1 rounded-full text-xs font-medium transition-colors ${selectedCategoria === cat ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                      {cat}
                    </button>
                  ))}
                </div>
              )}
            </div>
            <table className="w-full">
            <thead className="bg-gray-50 border-b border-gray-200">
              <tr>
                <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Nombre</th>
                <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Categoría</th>
                <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Porciones</th>
                <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Tiempo</th>
                <th className="text-center px-4 py-3 text-sm font-medium text-gray-600">Base</th>
                <th className="text-left px-4 py-3 text-sm font-medium text-gray-600">Alérgenos</th>
                <th className="text-right px-4 py-3 text-sm font-medium text-gray-600">Acciones</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-200">
              {recetas.filter((r) => {
                if (selectedCategoria && r.categoria !== selectedCategoria) return false;
                const q = searchTerm.toLowerCase();
                return !q || r.nombre.toLowerCase().includes(q) || (r.categoria ?? "").toLowerCase().includes(q);
              }).map((r) => (
                <tr
                  key={r.id}
                  className="hover:bg-gray-50 cursor-pointer"
                  onClick={() => setSelectedReceta(r)}
                >
                  <td className="px-4 py-3 text-sm font-medium text-gray-800">{r.nombre}</td>
                  <td className="px-4 py-3 text-sm text-gray-600">{r.categoria ?? "-"}</td>
                  <td className="px-4 py-3 text-sm text-gray-600 text-right">{r.porciones}</td>
                  <td className="px-4 py-3 text-sm text-gray-600 text-right">
                    {r.tiempo_preparacion ? `${r.tiempo_preparacion} min` : "-"}
                  </td>
                  <td className="px-4 py-3 text-sm text-gray-600 text-center">
                    {r.es_base ? "✓" : ""}
                  </td>
                  <td className="px-4 py-3 text-sm">
                    {alergenosMap[r.id] && alergenosMap[r.id].length > 0 ? (
                      <div className="flex flex-wrap gap-1">
                        {alergenosMap[r.id].map((a) => (
                          <span key={a} className={`px-2 py-0.5 rounded-full text-xs font-medium ${getAlergenoColor(a)}`}>
                            {getAlergenoLabel(a)}
                          </span>
                        ))}
                      </div>
                    ) : (
                      <span className="text-gray-400">-</span>
                    )}
                  </td>
                  <td className="px-4 py-3 text-sm text-right" onClick={(e) => e.stopPropagation()}>
                    <button
                      onClick={() => handleEdit(r)}
                      className="text-blue-600 hover:text-blue-800 mr-3"
                    >
                      <Pencil size={16} />
                    </button>
                    <button
                      onClick={() => handleDelete(r.id)}
                      className="text-red-600 hover:text-red-800"
                    >
                      <Trash2 size={16} />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          </>
        )}
      </div>
    </div>
  );
}
