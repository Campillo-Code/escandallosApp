import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ShoppingCart, Trash2, X, Clock, TrendingUp, FileText, Printer } from "lucide-react";
import SearchBar from "../components/SearchBar";

interface CajaCategoria {
  id: number;
  nombre: string;
  precio: number;
  plus: number;
  orden: number;
  activa: boolean;
}

interface PlatoCaja {
  id: number;
  categoria_id: number;
  nombre: string;
  plus: number;
  activo: boolean;
  activo_pedido: boolean;
  activo_encargo: boolean;
  foto: string | null;
  iva_porcentaje: number;
  precio_venta_entero: number | null;
  tipo_receta: string | null;
}

interface TicketItem {
  categoria: string;
  descripcion: string;
  cantidad: number;
  precio_unitario: number;
  subtotal: number;
  iva_porcentaje: number;
}

interface CajaTicket {
  id: number;
  fecha: string;
  hora: string;
  total: number;
  items: string;
  notas: string | null;
  metodo_pago: string | null;
  tipo: string | null;
}

interface CajaResumen {
  total_vendido: number;
  num_tickets: number;
  ticket_medio: number;
  por_categoria: { categoria: string; total: number; cantidad: number }[];
}

export default function Caja() {
  const [categorias, setCategorias] = useState<CajaCategoria[]>([]);
  const [platos, setPlatos] = useState<PlatoCaja[]>([]);
  const [ticket, setTicket] = useState<TicketItem[]>([]);
  const [showAddModal, setShowAddModal] = useState(false);
  const [busquedaPlato, setBusquedaPlato] = useState("");
  const [selectedCategoria, setSelectedCategoria] = useState<CajaCategoria | null>(null);
  const [selectedPlato, setSelectedPlato] = useState<number>(0);
  const [cantidad, setCantidad] = useState(1);
  const [notas, setNotas] = useState("");
  const [metodoPago, setMetodoPago] = useState("efectivo");
  const [resumen, setResumen] = useState<CajaResumen | null>(null);
  const [menuDelDia, setMenuDelDia] = useState<{ primero_id: number | null; segundo_id: number | null; postre_id: number | null; precio_base: number } | null>(null);
  const [showMenuModal, setShowMenuModal] = useState(false);
  const [menuLocal, setMenuLocal] = useState<{ primero_id: number | null; segundo_id: number | null; postre_id: number | null }>({ primero_id: null, segundo_id: null, postre_id: null });
  const [ticketsHoy, setTicketsHoy] = useState<CajaTicket[]>([]);
  const [showHistory, setShowHistory] = useState(false);
  const [showDeleteConfirm, setShowDeleteConfirm] = useState<number | null>(null);
  const [showDatáfonoModal, setShowDatáfonoModal] = useState(false);
  const [ticketOrigen, setTicketOrigen] = useState<string>("pedido");
  const [importeRecibido, setImporteRecibido] = useState<string>("");
  const [error, setError] = useState("");

  const getLocalDate = () => {
    const now = new Date();
    return `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;
  };

  // Menu state
  const [menuPrimero, setMenuPrimero] = useState<number>(0);
  const [menuSegundo, setMenuSegundo] = useState<number>(0);
  const [menuPostre, setMenuPostre] = useState<number>(0);
  const [menuBebida, setMenuBebida] = useState<number>(0);
  const [menuCursoActivo, setMenuCursoActivo] = useState<string | null>(null);

  const loadCategorias = async () => {
    try {
      const data = await invoke<CajaCategoria[]>("get_caja_categorias");
      setCategorias(data.filter(c => c.activa));
    } catch (e) { setError(String(e)); }
  };

  const loadResumen = async () => {
    try {
      const data = await invoke<CajaResumen>("get_caja_resumen", { fecha: null });
      setResumen(data);
    } catch (e) {
      console.error("[Caja] Error cargando resumen:", e);
      setError("Error resumen: " + String(e));
    }
  };

  const loadTicketsHoy = async () => {
    try {
      const hoy = getLocalDate();
      console.log("[Caja] Cargando tickets del día:", hoy);
      const data = await invoke<CajaTicket[]>("get_caja_tickets", { fechaDesde: hoy, fechaHasta: hoy });
      console.log("[Caja] Tickets obtenidos:", data.length, data);
      setTicketsHoy(data);
    } catch (e) { console.error("[Caja] Error cargando tickets:", e); setError("Error cargando historial: " + String(e)); }
  };

  useEffect(() => {
    loadCategorias();
    loadResumen();
    loadTicketsHoy();
    // Cargar menú del día
    invoke<{ primero_id: number | null; segundo_id: number | null; postre_id: number | null; precio_base: number }[]>("get_menu_del_dia_hoy")
      .then(data => { if (data) setMenuDelDia(data as any); })
      .catch(() => {});
    // Cargar pedido pendiente de cobro
    const pedidoCobrar = localStorage.getItem("pedido_cobrar");
    if (pedidoCobrar) {
      try {
        const pedido = JSON.parse(pedidoCobrar);
        setTicket(pedido.items);
        setNotas(pedido.notas || "");
        if (pedido.tipo) setTicketOrigen(pedido.tipo);
        localStorage.removeItem("pedido_cobrar");
      } catch (e) { console.error(e); }
    }
  }, []);

  const loadPlatos = async (catId: number) => {
    try {
      const data = await invoke<PlatoCaja[]>("get_platos_caja", { categoriaId: catId });
      setPlatos(data.filter(p => p.activo_pedido));
    } catch (e) { console.error(e); }
  };

  const loadAllPlatos = async () => {
    try {
      const data = await invoke<PlatoCaja[]>("get_platos_caja", { categoriaId: null });
      setPlatos(data.filter(p => p.activo && p.activo_pedido));
    } catch (e) { console.error(e); }
  };

  const isMenu = (cat: CajaCategoria) => cat.nombre.toLowerCase().includes("men");

  const openAddModal = async (cat: CajaCategoria) => {
    setSelectedCategoria(cat);
    setSelectedPlato(0);
    setBusquedaPlato("");
    setCantidad(1);
    setMenuPrimero(0);
    setMenuSegundo(0);
    setMenuPostre(0);
    setMenuBebida(0);
    setMenuCursoActivo(null);
    setShowAddModal(true);
    if (isMenu(cat)) {
      try {
        const data = await invoke<PlatoCaja[]>("get_platos_caja", { categoriaId: null });
        setPlatos(data);
      } catch (e) { console.error(e); }
    } else {
      loadPlatos(cat.id);
    }
  };

  const platosVisibles = platos.filter(p =>
    !busquedaPlato || p.nombre.toLowerCase().includes(busquedaPlato.toLowerCase())
  );

  const getPrecio = () => {
    if (!selectedCategoria) return 0;
    const plato = platos.find(p => p.id === selectedPlato);
    const plus = plato?.plus || 0;
    return selectedCategoria.precio + plus;
  };

  const addItem = () => {
    if (!selectedCategoria) return;

    if (isMenu(selectedCategoria)) {
      // Menú: add 4 items (primero, segundo, postre, optionally bebida)
      const precio = selectedCategoria.precio;
      const items: TicketItem[] = [];
      const catName = selectedCategoria.nombre;

      if (menuPrimero) {
        const p = platos.find(p => p.id === menuPrimero);
        items.push({ categoria: catName, descripcion: `Primero: ${p?.nombre ?? ""}`, cantidad: 1, precio_unitario: 0, subtotal: 0, iva_porcentaje: p?.iva_porcentaje ?? 10 });
      }
      if (menuSegundo) {
        const p = platos.find(p => p.id === menuSegundo);
        items.push({ categoria: catName, descripcion: `Segundo: ${p?.nombre ?? ""}`, cantidad: 1, precio_unitario: 0, subtotal: 0, iva_porcentaje: p?.iva_porcentaje ?? 10 });
      }
      if (menuPostre) {
        const p = platos.find(p => p.id === menuPostre);
        items.push({ categoria: catName, descripcion: `Postre: ${p?.nombre ?? ""}`, cantidad: 1, precio_unitario: 0, subtotal: 0, iva_porcentaje: p?.iva_porcentaje ?? 10 });
      }
      if (menuBebida) {
        const p = platos.find(p => p.id === menuBebida);
        items.push({ categoria: catName, descripcion: `Bebida: ${p?.nombre ?? ""}`, cantidad: 1, precio_unitario: 0, subtotal: 0, iva_porcentaje: p?.iva_porcentaje ?? 10 });
      }

      if (items.length === 0) return;

      // First item gets the full price, rest are 0
      items[0].precio_unitario = precio;
      items[0].subtotal = precio;

      setTicket(prev => [...prev, ...items]);
    } else {
      // Regular category
      if (!selectedPlato) return;
      const p = platos.find(p => p.id === selectedPlato);
      if (!p) return;
      const precio = getPrecio();
      const subtotal = precio * cantidad;
      setTicket(prev => [...prev, {
        categoria: selectedCategoria.nombre,
        descripcion: p.nombre,
        cantidad,
        precio_unitario: precio,
        subtotal,
        iva_porcentaje: p.iva_porcentaje ?? 10,
      }]);
    }
    setShowAddModal(false);
  };

  const removeItem = (index: number) => {
    setTicket(prev => prev.filter((_, i) => i !== index));
  };

  const totalTicket = ticket.reduce((sum, item) => sum + item.subtotal, 0);

  const cobrar = async () => {
    if (ticket.length === 0) return;
    if (metodoPago === "tarjeta") {
      setShowDatáfonoModal(true);
      return;
    }
    // Validar importe recibido en efectivo
    if (metodoPago === "efectivo" && importeRecibido) {
      const recibido = parseFloat(importeRecibido);
      if (isNaN(recibido) || recibido < totalTicket) {
        alert(`El importe recibido (${recibido.toFixed(2)} €) es inferior al total (${totalTicket.toFixed(2)} €)`);
        return;
      }
    }
    try {
      console.log("[Caja] Cobrando:", { items: ticket, total: totalTicket, notas, metodoPago, tipo: ticketOrigen });
      await invoke("create_caja_ticket", {
        input: { items: ticket, total: totalTicket, notas: notas || null, metodo_pago: metodoPago, tipo: ticketOrigen }
      });
      console.log("[Caja] Ticket creado OK");
      // Abrir caja registradora si está en efectivo
      if (metodoPago === "efectivo") {
        try {
          await invoke("open_cash_drawer", { puerto: localStorage.getItem("cash_drawer_port") || null });
        } catch (e) {
          alert("No se pudo abrir la caja registradora: " + e);
        }
      }
      setTicket([]);
      setNotas("");
      setMetodoPago("efectivo");
      setTicketOrigen("pedido");
      setImporteRecibido("");
      await loadResumen();
      await loadTicketsHoy();
    } catch (e) { console.error("[Caja] Error cobrando:", e); setError(String(e)); }
  };

  const confirmarDatáfono = async () => {
    try {
      console.log("[Caja] Confirmando datáfono:", { items: ticket, total: totalTicket, notas, tipo: ticketOrigen });
      await invoke("create_caja_ticket", {
        input: { items: ticket, total: totalTicket, notas: notas || null, metodo_pago: "tarjeta", tipo: ticketOrigen }
      });
      console.log("[Caja] Ticket datáfono creado OK");
      setTicket([]);
      setNotas("");
      setMetodoPago("efectivo");
      setTicketOrigen("pedido");
      setShowDatáfonoModal(false);
      await loadResumen();
      await loadTicketsHoy();
    } catch (e) { console.error("[Caja] Error datáfono:", e); setError(String(e)); }
  };

  const deleteTicket = async (id: number) => {
    try {
      await invoke("delete_caja_ticket", { id });
      setShowDeleteConfirm(null);
      loadResumen();
      loadTicketsHoy();
    } catch (e) { setError(String(e)); }
  };

  const imprimirTicket = async (ticket: CajaTicket) => {
    try {
      const items: TicketItem[] = JSON.parse(ticket.items);
      // Obtener impresora seleccionada del sistema
      const printers = await invoke<string[]>("list_system_printers");
      const savedPrinter = localStorage.getItem("selected_printer_name");
      const printerName = savedPrinter && printers.includes(savedPrinter) ? savedPrinter : printers[0];
      if (!printerName) { setError("No hay impresoras instaladas"); return; }
      await invoke("print_ticket_system", {
        data: {
          fecha: ticket.fecha,
          hora: ticket.hora,
          total: ticket.total,
          metodo_pago: ticket.metodo_pago,
          notas: ticket.notas,
          items: items.map(i => ({
            descripcion: i.descripcion,
            cantidad: i.cantidad,
            precio_unitario: i.precio_unitario,
            subtotal: i.subtotal,
          })),
        },
        printerName,
      });
    } catch (e) { setError("Error imprimiendo: " + String(e)); }
  };

  const getMenuPlatos = (catName: string) => {
    const cats = categorias.filter(c => c.nombre.toLowerCase().includes(catName.toLowerCase()));
    if (cats.length === 0) return [];
    const catIds = cats.map(c => c.id);
    return platos.filter(p => catIds.includes(p.categoria_id));
  };

  return (
    <div className="p-6 h-full flex flex-col">
      <div className="flex items-center justify-between mb-4">
        <h1 className="text-2xl font-bold text-gray-800 flex items-center gap-2">
          <ShoppingCart size={28} /> Caja
        </h1>
        <div className="flex gap-2">
          <button onClick={() => setShowHistory(true)} className="flex items-center gap-2 px-3 py-2 bg-gray-100 text-gray-700 rounded-lg hover:bg-gray-200 transition-colors text-sm">
            <Clock size={16} /> Historial
          </button>
        </div>
      </div>

      {error && (
        <div className="mb-3 p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm flex justify-between">
          {error} <button onClick={() => setError("")}><X size={16} /></button>
        </div>
      )}

      <div className="flex-1 flex gap-4 min-h-0">
        {/* Left: Categories + Ticket items */}
        <div className="flex-1 flex flex-col gap-4">
          {/* Category buttons */}
          {/* Menú del Día */}
          {menuDelDia && (
            <button onClick={() => {
              setShowMenuModal(true);
              setMenuCursoActivo(null);
              setMenuLocal({ primero_id: menuDelDia.primero_id, segundo_id: menuDelDia.segundo_id, postre_id: menuDelDia.postre_id });
              loadAllPlatos();
            }}
              className="w-full bg-gradient-to-r from-amber-500 to-orange-500 text-white rounded-xl p-4 text-center hover:shadow-lg transition-all mb-2">
              <div className="font-bold text-lg">Menú del Día</div>
              <div className="text-2xl font-bold mt-1">{menuDelDia.precio_base.toFixed(2)} €</div>
              <div className="text-xs opacity-80 mt-1">Toca para ver los platos</div>
            </button>
          )}

          <div className="grid grid-cols-4 gap-2">
            {categorias.map((cat) => (
              <button key={cat.id} onClick={() => openAddModal(cat)}
                className="relative bg-white border-2 border-gray-200 rounded-xl p-3 text-center hover:border-blue-400 hover:shadow-md transition-all group">
                <div className="font-semibold text-gray-800 text-sm group-hover:text-blue-600">{cat.nombre}</div>
                <div className="text-lg font-bold text-blue-600 mt-1">{cat.precio.toFixed(2)} €</div>
                {cat.plus > 0 && (
                  <div className="text-xs text-orange-500 mt-0.5">+ {cat.plus.toFixed(2)} €</div>
                )}
              </button>
            ))}
          </div>

          {/* Current ticket items */}
          <div className="flex-1 bg-white rounded-xl border overflow-auto">
            {ticket.length === 0 ? (
              <div className="h-full flex items-center justify-center text-gray-400">
                <div className="text-center">
                  <ShoppingCart size={48} className="mx-auto mb-2 opacity-30" />
                  <p>Selecciona una categoría para empezar</p>
                </div>
              </div>
            ) : (
              <table className="w-full">
                <thead className="bg-gray-50 border-b sticky top-0">
                  <tr>
                    <th className="text-left px-4 py-2 text-xs font-medium text-gray-500">Categoría</th>
                    <th className="text-left px-4 py-2 text-xs font-medium text-gray-500">Descripción</th>
                    <th className="text-center px-4 py-2 text-xs font-medium text-gray-500">Uds</th>
                    <th className="text-right px-4 py-2 text-xs font-medium text-gray-500">Precio</th>
                    <th className="text-center px-4 py-2 text-xs font-medium text-gray-500">IVA</th>
                    <th className="text-right px-4 py-2 text-xs font-medium text-gray-500">Subtotal</th>
                    <th className="w-10"></th>
                  </tr>
                </thead>
                <tbody className="divide-y">
                  {ticket.map((item, i) => (
                    <tr key={i} className="hover:bg-gray-50">
                      <td className="px-4 py-2 text-sm">
                        <span className="inline-block px-2 py-0.5 bg-blue-100 text-blue-700 rounded-full text-xs font-medium">{item.categoria}</span>
                      </td>
                      <td className="px-4 py-2 text-sm font-medium">{item.descripcion}</td>
                      <td className="px-4 py-2 text-sm text-center">{item.cantidad}</td>
                      <td className="px-4 py-2 text-sm text-right font-mono">{item.precio_unitario.toFixed(2)} €</td>
                      <td className="px-4 py-2 text-sm text-center">
                        <span className={`text-xs px-1.5 py-0.5 rounded ${(item.iva_porcentaje ?? 10) === 21 ? "bg-red-100 text-red-700" : "bg-gray-100 text-gray-600"}`}>
                          {item.iva_porcentaje ?? 10}%
                        </span>
                      </td>
                      <td className="px-4 py-2 text-sm text-right font-mono font-semibold">{item.subtotal.toFixed(2)} €</td>
                      <td className="px-2">
                        <button onClick={() => removeItem(i)} className="p-1 text-gray-400 hover:text-red-600 rounded transition-colors">
                          <Trash2 size={14} />
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        </div>

        {/* Right: Ticket summary + Resumen */}
        <div className="w-80 flex flex-col gap-4">
          <div className="bg-white rounded-xl border p-4">
            <div className="text-sm text-gray-500 mb-2">Ticket actual</div>
            <div className="flex justify-between items-baseline mb-1">
              <span className="text-sm text-gray-600">{ticket.length} artículos</span>
              <span className="text-3xl font-bold text-gray-800">{totalTicket.toFixed(2)} €</span>
            </div>
            {ticket.length > 0 && (() => {
              const baseImponible = ticket.reduce((sum, item) => {
                const base = item.precio_unitario / (1 + (item.iva_porcentaje ?? 10) / 100);
                return sum + base * item.cantidad;
              }, 0);
              const cuotaIva = totalTicket - baseImponible;
              return (
                <div className="text-xs text-gray-400 mb-3 flex justify-between">
                  <span>Base: {baseImponible.toFixed(2)} €</span>
                  <span>IVA: {cuotaIva.toFixed(2)} €</span>
                </div>
              );
            })()}
            <div className="mb-3">
              <input value={notas} onChange={(e) => setNotas(e.target.value)}
                placeholder="Notas (opcional)"
                className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm focus:ring-2 focus:ring-blue-500 focus:border-transparent" />
            </div>
            <div className="mb-3">
              <label className="block text-xs text-gray-500 mb-1">Método de pago</label>
              <div className="grid grid-cols-2 gap-1">
                {[
                  { id: "efectivo", label: "Efectivo" },
                  { id: "tarjeta", label: "Tarjeta" },
                ].map(m => (
                  <button key={m.id} onClick={() => { setMetodoPago(m.id); setImporteRecibido(""); }}
                    className={`py-1.5 text-xs font-medium rounded-lg border transition-colors ${
                      metodoPago === m.id
                        ? "bg-blue-600 text-white border-blue-600"
                        : "bg-white text-gray-700 border-gray-300 hover:border-blue-400"
                    }`}>
                    {m.label}
                  </button>
                ))}
              </div>
            </div>
            {metodoPago === "efectivo" && ticket.length > 0 && (
              <div className="mb-3 bg-amber-50 border border-amber-200 rounded-lg p-3">
                <label className="block text-xs text-amber-700 font-medium mb-1">Importe recibido del cliente (€)</label>
                <input type="number" step="0.01" min="0" value={importeRecibido} onChange={(e) => setImporteRecibido(e.target.value)}
                  placeholder="0.00"
                  className="w-full border border-amber-300 rounded-lg px-3 py-2 text-sm font-mono focus:ring-2 focus:ring-amber-500 focus:border-transparent" />
                {importeRecibido && parseFloat(importeRecibido) >= totalTicket && (
                  <div className="mt-2 flex justify-between items-center">
                    <span className="text-xs text-amber-700 font-medium">Cambio a devolver:</span>
                    <span className="text-lg font-bold text-green-700">{(parseFloat(importeRecibido) - totalTicket).toFixed(2)} €</span>
                  </div>
                )}
                {importeRecibido && parseFloat(importeRecibido) < totalTicket && (
                  <div className="mt-2 text-xs text-red-600 font-medium">Faltan {(totalTicket - parseFloat(importeRecibido)).toFixed(2)} €</div>
                )}
              </div>
            )}
            <button onClick={cobrar} disabled={ticket.length === 0}
              className="w-full py-3 bg-green-600 text-white font-bold rounded-xl hover:bg-green-700 transition-colors disabled:opacity-40 disabled:cursor-not-allowed text-lg">
              Cobrar {totalTicket.toFixed(2)} €
            </button>
            {ticket.length > 0 && (
              <button onClick={() => { setTicket([]); setNotas(""); }}
                className="w-full mt-2 py-2 text-sm text-gray-500 hover:text-red-600 transition-colors">
                Cancelar ticket
              </button>
            )}
          </div>

          {resumen && (
            <div className="bg-white rounded-xl border p-4 flex-1 overflow-auto">
              <div className="text-sm text-gray-500 mb-3 flex items-center gap-1"><TrendingUp size={14} /> Resumen hoy</div>
              <div className="grid grid-cols-2 gap-3 mb-4">
                <div className="bg-blue-50 rounded-lg p-2 text-center">
                  <div className="text-lg font-bold text-blue-700">{resumen.total_vendido.toFixed(2)} €</div>
                  <div className="text-xs text-blue-500">Total</div>
                </div>
                <div className="bg-green-50 rounded-lg p-2 text-center">
                  <div className="text-lg font-bold text-green-700">{resumen.num_tickets}</div>
                  <div className="text-xs text-green-500">Tickets</div>
                </div>
                <div className="col-span-2 bg-gray-50 rounded-lg p-2 text-center">
                  <div className="text-sm font-semibold text-gray-700">{resumen.ticket_medio.toFixed(2)} € ticket medio</div>
                </div>
              </div>
              {resumen.por_categoria.length > 0 && (
                <div className="space-y-1">
                  {resumen.por_categoria.map((cat, i) => (
                    <div key={i} className="flex justify-between text-sm">
                      <span className="text-gray-600">{cat.categoria} ×{cat.cantidad}</span>
                      <span className="font-mono font-medium">{cat.total.toFixed(2)} €</span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Add item modal */}
      {showAddModal && selectedCategoria && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
          <div className="bg-white rounded-xl shadow-xl w-full max-w-lg">
            <div className="flex items-center justify-between px-6 py-4 border-b">
              <h2 className="text-lg font-semibold">{selectedCategoria.nombre}</h2>
              <button onClick={() => setShowAddModal(false)} className="p-1 hover:bg-gray-100 rounded-lg"><X size={20} /></button>
            </div>
            <div className="p-6 space-y-4">
              {isMenu(selectedCategoria) ? (
                <>
                  {menuCursoActivo === null ? (
                    <>
                      <p className="text-sm text-gray-500">Selecciona los platos del menú:</p>
                      <div className="space-y-2">
                        {[
                          { key: "primero", label: "Primero", value: menuPrimero, filter: "primero" },
                          { key: "segundo", label: "Segundo", value: menuSegundo, filter: "segundo" },
                          { key: "postre", label: "Postre", value: menuPostre, filter: "postre" },
                          { key: "bebida", label: "Bebida (opcional)", value: menuBebida, filter: "bebida" },
                        ].map((curso) => {
                          const platoSeleccionado = curso.value > 0 ? platos.find(p => p.id === curso.value) : null;
                          return (
                            <button
                              key={curso.key}
                              onClick={() => setMenuCursoActivo(curso.key)}
                              className="w-full flex items-center gap-3 p-3 rounded-xl border-2 border-gray-200 hover:border-blue-300 hover:bg-blue-50 transition-all text-left"
                            >
                              <div className="w-12 h-12 rounded-lg overflow-hidden bg-gray-100 shrink-0">
                                {platoSeleccionado?.foto ? (
                                  <img src={platoSeleccionado.foto} alt="" className="w-full h-full object-cover" />
                                ) : (
                                  <div className="w-full h-full bg-gradient-to-br from-blue-100 to-blue-200 flex items-center justify-center">
                                    <span className="text-lg">🍽️</span>
                                  </div>
                                )}
                              </div>
                              <div className="flex-1 min-w-0">
                                <div className="text-xs text-gray-400">{curso.label}</div>
                                <div className={`text-sm font-medium truncate ${platoSeleccionado ? "text-gray-800" : "text-gray-400"}`}>
                                  {platoSeleccionado?.nombre ?? "Tocar para seleccionar"}
                                </div>
                              </div>
                              <div className="text-gray-300">›</div>
                            </button>
                          );
                        })}
                      </div>
                      <div className="text-right text-sm text-gray-500">
                        Precio: <span className="font-bold text-gray-800">{selectedCategoria.precio.toFixed(2)} €</span>
                      </div>
                    </>
                  ) : (
                    <>
                      <button
                        onClick={() => setMenuCursoActivo(null)}
                        className="flex items-center gap-1 text-sm text-blue-600 hover:text-blue-800 mb-2"
                      >
                        ← Volver al menú
                      </button>
                      <label className="block text-sm font-medium text-gray-700 mb-2">
                        {menuCursoActivo === "primero" ? "Primero" : menuCursoActivo === "segundo" ? "Segundo" : menuCursoActivo === "postre" ? "Postre" : "Bebida"}
                      </label>
                      {getMenuPlatos(menuCursoActivo).length === 0 ? (
                        <p className="text-xs text-gray-400">No hay platos disponibles</p>
                      ) : (
                        <div className="grid grid-cols-3 gap-2 max-h-60 overflow-y-auto pr-1">
                          {getMenuPlatos(menuCursoActivo).map((p) => {
                            const currentVal = menuCursoActivo === "primero" ? menuPrimero : menuCursoActivo === "segundo" ? menuSegundo : menuCursoActivo === "postre" ? menuPostre : menuBebida;
                            const setCurrent = menuCursoActivo === "primero" ? setMenuPrimero : menuCursoActivo === "segundo" ? setMenuSegundo : menuCursoActivo === "postre" ? setMenuPostre : setMenuBebida;
                            const isSelected = currentVal === p.id;
                            return (
                              <button
                                key={p.id}
                                onClick={() => { setCurrent(isSelected ? 0 : p.id); setMenuCursoActivo(null); }}
                                className={`relative rounded-xl border-2 overflow-hidden transition-all ${
                                  isSelected
                                    ? "border-blue-500 ring-2 ring-blue-200 shadow-md"
                                    : "border-gray-200 hover:border-blue-300 hover:shadow-sm"
                                }`}
                              >
                                {p.foto ? (
                                  <div className="aspect-square w-full overflow-hidden bg-gray-100">
                                    <img src={p.foto} alt={p.nombre} className="w-full h-full object-cover" />
                                  </div>
                                ) : (
                                  <div className="aspect-square w-full bg-gradient-to-br from-blue-100 to-blue-200 flex items-center justify-center p-1">
                                    <span className="text-xs font-semibold text-blue-700 text-center leading-tight">{p.nombre}</span>
                                  </div>
                                )}
                                <div className="px-1.5 py-1 text-center bg-white">
                                  <span className="text-[10px] font-medium text-gray-700 truncate block">{p.nombre}</span>
                                </div>
                              </button>
                            );
                          })}
                        </div>
                      )}
                    </>
                  )}
                </>
              ) : (
                <>
                  {/* Grid de platos */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-2">Selecciona plato</label>
                    {platos.length === 0 ? (
                      <p className="text-xs text-orange-500">No hay platos en esta categoría. Añádelos en Precios Caja → Platos.</p>
                    ) : (
                      <>
                      <div className="mb-2">
                        <SearchBar value={busquedaPlato} onChange={setBusquedaPlato} placeholder="Buscar plato..." />
                      </div>
                      {platosVisibles.length === 0 ? (
                        <p className="text-xs text-gray-400 py-2">Sin resultados para «{busquedaPlato}» — borra la búsqueda para ver todos</p>
                      ) : (
                      <div className="grid grid-cols-3 gap-2 max-h-60 overflow-y-auto pr-1">
                        {platosVisibles.map((p) => {
                          const fotoUrl = p.foto || null;
                          const isSelected = selectedPlato === p.id;
                          return (
                            <button
                              key={p.id}
                              onClick={() => setSelectedPlato(p.id)}
                              className={`relative rounded-xl border-2 overflow-hidden transition-all ${
                                isSelected
                                  ? "border-blue-500 ring-2 ring-blue-200 shadow-md"
                                  : "border-gray-200 hover:border-blue-300 hover:shadow-sm"
                              }`}
                            >
                              {fotoUrl ? (
                                <div className="aspect-square w-full overflow-hidden bg-gray-100">
                                  <img src={fotoUrl} alt={p.nombre} className="w-full h-full object-cover" />
                                </div>
                              ) : (
                                <div className="aspect-square w-full bg-gradient-to-br from-blue-100 to-blue-200 flex items-center justify-center p-2">
                                  <span className="text-sm font-semibold text-blue-700 text-center leading-tight">{p.nombre}</span>
                                </div>
                              )}
                              <div className="px-2 py-1.5 text-center bg-white">
                                <span className="text-xs font-medium text-gray-700 truncate block">{p.nombre}</span>
                              </div>
                            </button>
                          );
                        })}
                      </div>
                      )}
                      </>
                    )}
                  </div>

                  {/* Controles solo si hay plato seleccionado */}
                  {selectedPlato > 0 && (
                    <>
                      {(() => {
                        const plato = platos.find(p => p.id === selectedPlato);
                        const plus = plato?.plus || 0;
                        if (plus > 0) {
                          return (
                            <div className="flex items-center gap-2 p-3 bg-orange-50 rounded-lg border border-orange-200">
                              <span className="text-sm font-medium text-orange-800">Plus</span>
                              <span className="text-orange-600">+{plus.toFixed(2)} €</span>
                            </div>
                          );
                        }
                        return null;
                      })()}

                      <div className="grid grid-cols-2 gap-3">
                        <div>
                          <label className="block text-sm font-medium text-gray-700 mb-1">Cantidad</label>
                          <div className="flex items-center border border-gray-300 rounded-lg overflow-hidden">
                            <button onClick={() => setCantidad(Math.max(1, cantidad - 1))}
                              className="px-3 py-2 hover:bg-gray-100 text-lg font-bold">−</button>
                            <span className="flex-1 text-center font-semibold text-lg">{cantidad}</span>
                            <button onClick={() => setCantidad(cantidad + 1)}
                              className="px-3 py-2 hover:bg-gray-100 text-lg font-bold">+</button>
                          </div>
                        </div>
                        <div>
                          <label className="block text-sm font-medium text-gray-700 mb-1">Precio</label>
                          <div className="flex items-center border border-gray-200 rounded-lg px-3 py-2 bg-gray-50">
                            <span className="font-mono font-bold text-lg text-blue-600">{getPrecio().toFixed(2)} €</span>
                          </div>
                        </div>
                      </div>

                      <div className="text-right text-sm text-gray-500">
                        Subtotal: <span className="font-bold text-gray-800">{(getPrecio() * cantidad).toFixed(2)} €</span>
                      </div>
                    </>
                  )}
                </>
              )}
            </div>
            <div className="flex gap-3 justify-end px-6 py-4 border-t bg-gray-50 rounded-b-xl">
              <button onClick={() => setShowAddModal(false)} className="px-4 py-2 border border-gray-300 rounded-lg hover:bg-gray-50 transition-colors">Cancelar</button>
              <button onClick={addItem}
                disabled={isMenu(selectedCategoria) ? (!menuPrimero && !menuSegundo && !menuPostre) : !selectedPlato}
                className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-40 font-medium">
                Añadir
              </button>
            </div>
          </div>
        </div>
      )}

      {/* History modal */}
      {showHistory && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
          <div className="bg-white rounded-xl shadow-xl w-full max-w-2xl max-h-[80vh] flex flex-col">
            <div className="flex items-center justify-between px-6 py-4 border-b">
              <h2 className="text-lg font-semibold flex items-center gap-2"><FileText size={20} /> Tickets de hoy</h2>
              <button onClick={() => setShowHistory(false)} className="p-1 hover:bg-gray-100 rounded-lg"><X size={20} /></button>
            </div>
            <div className="flex-1 overflow-auto p-6">
              {ticketsHoy.length === 0 ? (
                <p className="text-center text-gray-400 py-8">No hay tickets hoy</p>
              ) : (
                <div className="space-y-3">
                  {ticketsHoy.map((ticket) => {
                    const items: TicketItem[] = JSON.parse(ticket.items);
                    return (
                      <div key={ticket.id} className="border rounded-xl p-4 hover:shadow-sm transition-shadow">
                        <div className="flex justify-between items-start mb-2">
                          <div>
                            <span className="text-sm text-gray-500">{ticket.hora}</span>
                            <span className="ml-2 font-bold text-lg">{ticket.total.toFixed(2)} €</span>
                            {ticket.tipo === "encargo" && (
                              <span className="ml-2 inline-block px-1.5 py-0.5 rounded text-xs font-medium bg-amber-100 text-amber-700">📦 Encargo</span>
                            )}
                            {ticket.metodo_pago && ticket.metodo_pago !== "efectivo" && (
                              <span className={`ml-2 inline-block px-1.5 py-0.5 rounded text-xs font-medium ${
                                ticket.metodo_pago === "tarjeta" ? "bg-purple-100 text-purple-700" :
                                "bg-gray-100 text-gray-700"
                              }`}>
                                {ticket.metodo_pago === "tarjeta" ? "💳 Tarjeta" : ticket.metodo_pago}
                              </span>
                            )}
                          </div>
                          <div className="flex gap-1">
                            <button onClick={() => imprimirTicket(ticket)}
                              className="p-1.5 text-gray-400 hover:text-blue-600 hover:bg-blue-50 rounded-lg transition-colors" title="Imprimir ticket">
                              <Printer size={16} />
                            </button>
                            <button onClick={() => setShowDeleteConfirm(ticket.id)}
                              className="p-1.5 text-gray-400 hover:text-red-600 hover:bg-red-50 rounded-lg transition-colors" title="Eliminar">
                              <Trash2 size={16} />
                            </button>
                          </div>
                        </div>
                        <div className="space-y-1">
                          {items.map((item, i) => (
                            <div key={i} className="flex justify-between text-sm">
                              <span className="text-gray-600">
                                <span className="inline-block px-1.5 py-0.5 bg-blue-100 text-blue-700 rounded text-xs mr-1">{item.categoria}</span>
                                {item.descripcion} ×{item.cantidad}
                              </span>
                              <span className="font-mono">{item.subtotal.toFixed(2)} €</span>
                            </div>
                          ))}
                        </div>
                        {(() => {
                          const baseImponible = items.reduce((sum, item) => {
                            const base = item.precio_unitario / (1 + (item.iva_porcentaje ?? 10) / 100);
                            return sum + base * item.cantidad;
                          }, 0);
                          const cuotaIva = ticket.total - baseImponible;
                          return (
                            <div className="mt-2 text-xs text-gray-400 flex justify-between border-t border-gray-100 pt-2">
                              <span>Base: {baseImponible.toFixed(2)} €</span>
                              <span>IVA: {cuotaIva.toFixed(2)} €</span>
                            </div>
                          );
                        })()}
                        {ticket.notas && (
                          <div className="mt-2 text-xs text-gray-400 italic">📝 {ticket.notas}</div>
                        )}
                        {showDeleteConfirm === ticket.id && (
                          <div className="mt-3 flex gap-2 justify-end">
                            <button onClick={() => setShowDeleteConfirm(null)} className="px-3 py-1 text-sm border rounded-lg hover:bg-gray-50">Cancelar</button>
                            <button onClick={() => deleteTicket(ticket.id)} className="px-3 py-1 text-sm bg-red-600 text-white rounded-lg hover:bg-red-700">Eliminar</button>
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
            <div className="border-t px-6 py-3 flex justify-between items-center bg-gray-50 rounded-b-xl">
              <span className="text-sm text-gray-600 font-medium">Total ganado hoy</span>
              <span className="text-lg font-bold text-gray-800">{ticketsHoy.reduce((s, t) => s + t.total, 0).toFixed(2)} €</span>
            </div>
          </div>
        </div>
      )}

      {/* Menu del Dia Modal */}
      {showMenuModal && menuDelDia && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
          <div className="bg-white rounded-xl shadow-xl w-full max-w-lg">
            <div className="flex items-center justify-between px-6 py-4 border-b">
              <h2 className="text-lg font-semibold">Menú del Día — {menuDelDia.precio_base.toFixed(2)} €</h2>
              <button onClick={() => { setShowMenuModal(false); setMenuCursoActivo(null); }} className="p-1 hover:bg-gray-100 rounded-lg"><X size={20} /></button>
            </div>
            <div className="p-6">
              {menuCursoActivo === null ? (
                <div className="space-y-3">
                  {[
                    { key: "primero", label: "Primero", id: menuLocal.primero_id },
                    { key: "segundo", label: "Segundo", id: menuLocal.segundo_id },
                    { key: "postre", label: "Postre", id: menuLocal.postre_id },
                  ].map((curso) => {
                    const plato = platos.find(p => p.id === curso.id);
                    const plus = plato?.plus || 0;
                    return (
                      <button key={curso.key} onClick={() => setMenuCursoActivo(curso.key)}
                        className="w-full flex items-center gap-3 p-3 rounded-xl border-2 border-gray-200 hover:border-amber-300 hover:bg-amber-50 transition-all text-left">
                        <div className="w-12 h-12 rounded-lg overflow-hidden bg-gray-100 shrink-0">
                          {plato?.foto ? (
                            <img src={plato.foto} alt="" className="w-full h-full object-cover" />
                          ) : (
                            <div className="w-full h-full bg-gradient-to-br from-amber-100 to-amber-200 flex items-center justify-center">
                              <span className="text-lg">🍽️</span>
                            </div>
                          )}
                        </div>
                        <div className="flex-1 min-w-0">
                          <div className="text-xs text-gray-400">{curso.label}</div>
                          <div className={`text-sm font-medium truncate ${plato ? "text-gray-800" : "text-gray-400"}`}>
                            {plato?.nombre ?? "Tocar para seleccionar"}
                          </div>
                        </div>
                        {plus > 0 && <span className="text-xs text-orange-500 font-medium">+{plus.toFixed(2)}€</span>}
                        <div className="text-gray-300">›</div>
                      </button>
                    );
                  })}
                  <button onClick={() => {
                    // Añadir menú al ticket
                    const plusTotal = [
                      { id: menuLocal.primero_id },
                      { id: menuLocal.segundo_id },
                      { id: menuLocal.postre_id },
                    ].reduce((sum, c) => {
                      const p = platos.find(pl => pl.id === c.id);
                      return sum + (p?.plus || 0);
                    }, 0);
                    const precioTotal = menuDelDia.precio_base + plusTotal;
                    setTicket(prev => [...prev, {
                      categoria: "Menú del Día",
                      descripcion: "Menú del día",
                      cantidad: 1,
                      precio_unitario: precioTotal,
                      subtotal: precioTotal,
                      iva_porcentaje: 10,
                    }]);
                    setShowMenuModal(false);
                  }}
                    className="w-full py-3 bg-amber-500 text-white font-bold rounded-xl hover:bg-amber-600 transition-colors mt-4">
                    Añadir menú al ticket ({(menuDelDia.precio_base).toFixed(2)} €)
                  </button>
                </div>
              ) : (
                <div>
                  <button onClick={() => setMenuCursoActivo(null)}
                    className="flex items-center gap-1 text-sm text-amber-600 hover:text-amber-800 mb-3">
                    ← Volver al menú
                  </button>
                  <label className="block text-sm font-medium text-gray-700 mb-2">
                    {menuCursoActivo === "primero" ? "Primero" : menuCursoActivo === "segundo" ? "Segundo" : "Postre"}
                  </label>
                  <div className="grid grid-cols-2 gap-2 max-h-60 overflow-y-auto">
                    {platos.filter(p => {
                      const cat = categorias.find(c => c.id === p.categoria_id);
                      if (!cat) return false;
                      const catLower = cat.nombre.toLowerCase();
                      return catLower.includes(menuCursoActivo);
                    }).map(p => {
                      const plus = p.plus || 0;
                      return (
                        <button key={p.id} onClick={() => {
                          if (menuCursoActivo === "primero") setMenuLocal(prev => ({ ...prev, primero_id: p.id }));
                          else if (menuCursoActivo === "segundo") setMenuLocal(prev => ({ ...prev, segundo_id: p.id }));
                          else setMenuLocal(prev => ({ ...prev, postre_id: p.id }));
                          setMenuCursoActivo(null);
                        }}
                          className="text-left p-3 border-2 border-gray-200 rounded-xl hover:border-amber-300 hover:bg-amber-50 transition-all">
                          <div className="text-sm font-medium text-gray-800">{p.nombre}</div>
                          {plus > 0 && <div className="text-xs text-orange-500">+{plus.toFixed(2)}€</div>}
                        </button>
                      );
                    })}
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Modal Datáfono */}
      {showDatáfonoModal && (
        <div className="fixed inset-0 bg-black/60 flex items-center justify-center z-50 p-4">
          <div className="bg-white rounded-2xl shadow-2xl w-full max-w-md p-8 text-center">
            <div className="mb-2 text-gray-500 text-sm font-medium uppercase tracking-wide">Total a cobrar</div>
            <div className="text-6xl font-black text-gray-900 mb-6">{totalTicket.toFixed(2)} €</div>

            <div className="bg-amber-50 border border-amber-200 rounded-xl p-4 mb-6 text-left">
              <p className="text-sm text-amber-800 font-medium mb-1">Instrucciones:</p>
              <ol className="text-sm text-amber-700 list-decimal list-inside space-y-1">
                <li>Introduce este importe en el datáfono</li>
                <li>Entrega el datáfono al cliente para que pague</li>
                <li>Cuando el pago se haya completado, pulsa <b>Confirmar</b></li>
              </ol>
            </div>

            <div className="flex gap-3">
              <button onClick={() => setShowDatáfonoModal(false)}
                className="flex-1 py-3 border border-gray-300 text-gray-700 font-semibold rounded-xl hover:bg-gray-50 transition-colors">
                Cancelar
              </button>
              <button onClick={confirmarDatáfono}
                className="flex-1 py-3 bg-green-600 text-white font-bold rounded-xl hover:bg-green-700 transition-colors">
                Confirmar pago
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
