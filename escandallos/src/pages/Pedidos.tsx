import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ShoppingCart, X, Plus, Trash2, CreditCard, Pencil, Banknote } from "lucide-react";
import SearchableSelect from "../components/SearchableSelect";
import DateInput from "../components/DateInput";
import SearchBar from "../components/SearchBar";

interface WhatsappPedido {
  id: number;
  telefono: string;
  nombre_cliente: string | null;
  items: string;
  total: number;
  notas: string | null;
  tipo: string;
  estado: string;
  motivo_cancelacion: string | null;
  fecha_entrega: string | null;
  adelanto_importe: number;
  adelanto_fecha: string | null;
  created_at: string;
}

interface TicketItem {
  categoria: string;
  descripcion: string;
  cantidad: number;
  precio_unitario: number;
  subtotal: number;
  iva_porcentaje?: number;
  nombre?: string;
  precio?: number;
  modificacion?: string;
  precio_modificacion?: number;
}

interface CajaCategoria {
  id: number;
  nombre: string;
  precio: number;
  plus: number;
  activa: boolean;
}

interface PlatoCaja {
  id: number;
  categoria_id: number;
  nombre: string;
  plus: number;
  activo: boolean;
  precio_venta_entero: number | null;
  tipo_receta: string | null;
  iva_porcentaje?: number;
}

export default function Pedidos() {
  const [pedidos, setPedidos] = useState<WhatsappPedido[]>([]);
  const [filtroEstado, setFiltroEstado] = useState<string>("confirmado");
  const [filtroTipo, setFiltroTipo] = useState<string>("todos");
  const [searchTerm, setSearchTerm] = useState("");
  const [fechaDesde, setFechaDesde] = useState("");
  const [fechaHasta, setFechaHasta] = useState("");
  const [loading, setLoading] = useState(true);
  const [pedidoExpandido, setPedidoExpandido] = useState<number | null>(null);
  const [showAdelanto, setShowAdelanto] = useState<WhatsappPedido | null>(null);
  const [adelantoImporte, setAdelantoImporte] = useState("");
  const [adelantoFecha, setAdelantoFecha] = useState("");
  const [adelantoPago, setAdelantoPago] = useState<"efectivo" | "tarjeta">("efectivo");

  // Formulario nuevo pedido
  const [showForm, setShowForm] = useState(false);
  const [editandoId, setEditandoId] = useState<number | null>(null);
  const [formTipo, setFormTipo] = useState<"pedido" | "encargo">("pedido");
  const [formNombre, setFormNombre] = useState("");
  const [formTelefono, setFormTelefono] = useState("");
  const [formItems, setFormItems] = useState<{ categoria: string; descripcion: string; cantidad: number; precio_unitario: number; subtotal: number; iva_porcentaje: number; modificacion?: string; precio_modificacion?: number }[]>([]);
  const [formNotas, setFormNotas] = useState("");
  const [formFechaEntrega, setFormFechaEntrega] = useState("");
  const [categorias, setCategorias] = useState<CajaCategoria[]>([]);
  const [platos, setPlatos] = useState<PlatoCaja[]>([]);
  const [menuFecha, setMenuFecha] = useState<{ primero_id: number | null; segundo_id: number | null; postre_id: number | null; precio_base: number } | null>(null);

  const hoyISO = () => {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  };

  const loadPedidos = async () => {
    try {
      const data = await invoke<WhatsappPedido[]>("get_whatsapp_pedidos", {
        estado: filtroEstado === "todos" ? null : filtroEstado,
      });
      // Filtrar por tipo
      let filtrados = filtroTipo === "todos" ? data : data.filter(p => p.tipo === filtroTipo);
      // Filtrar por fechas
      if (fechaDesde) filtrados = filtrados.filter(p => p.created_at >= fechaDesde);
      if (fechaHasta) filtrados = filtrados.filter(p => p.created_at <= fechaHasta + " 23:59");
      setPedidos(filtrados);
    } catch (e) { console.error(e); }
    finally { setLoading(false); }
  };

  const loadCatalogo = async () => {
    try {
      const [cats, plats] = await Promise.all([
        invoke<CajaCategoria[]>("get_caja_categorias"),
        invoke<PlatoCaja[]>("get_platos_caja", { categoriaId: null }),
      ]);
      setCategorias(cats.filter(c => c.activa));
      setPlatos(plats.filter(p => p.activo));
    } catch (e) { console.error(e); }
  };

  useEffect(() => {
    setLoading(true);
    loadPedidos();
    loadCatalogo();
    const interval = setInterval(loadPedidos, 10000);
    return () => clearInterval(interval);
  }, [filtroEstado, filtroTipo, fechaDesde, fechaHasta]);

  useEffect(() => {
    let cancelado = false;
    if (!formFechaEntrega) {
      setMenuFecha(null);
      return;
    }
    invoke<any[]>("get_menu_del_dia", { fecha: formFechaEntrega })
      .then(data => { if (!cancelado) setMenuFecha(data && data.length > 0 ? data[0] : null); })
      .catch(() => { if (!cancelado) setMenuFecha(null); });
    return () => { cancelado = true; };
  }, [formFechaEntrega]);

  const openAdelanto = (p: WhatsappPedido) => {
    const restante = p.total - (Number(p.adelanto_importe) || 0);
    setAdelantoImporte((restante / 2).toFixed(2));
    setAdelantoFecha(hoyISO());
    setAdelantoPago("efectivo");
    setShowAdelanto(p);
  };

  const confirmarAdelanto = async () => {
    if (!showAdelanto) return;
    const importe = parseFloat(adelantoImporte.replace(",", "."));
    const restante = showAdelanto.total - (Number(showAdelanto.adelanto_importe) || 0);
    if (isNaN(importe) || importe <= 0) { alert("Introduce un importe válido"); return; }
    if (importe > restante + 0.001) { alert(`El importe no puede superar el resto pendiente (${restante.toFixed(2)} €)`); return; }
    try {
      await invoke("create_caja_ticket", {
        input: {
          items: [{
            categoria: "Encargo",
            descripcion: `Adelanto ${showAdelanto.nombre_cliente || showAdelanto.telefono}`,
            cantidad: 1,
            precio_unitario: importe,
            subtotal: importe,
            iva_porcentaje: 10,
          }],
          total: importe,
          notas: `Adelanto de encargo${showAdelanto.nombre_cliente ? " — " + showAdelanto.nombre_cliente : ""}`,
          metodo_pago: adelantoPago,
          tipo: "encargo",
          fecha: adelantoFecha,
        },
      });
      await invoke("registrar_adelanto_pedido", { id: showAdelanto.id, importe, fecha: adelantoFecha });
      setShowAdelanto(null);
      loadPedidos();
    } catch (e) { alert("Error al registrar el adelanto: " + e); }
  };

  const handleDelete = async (id: number) => {
    if (!confirm("¿Eliminar este pedido permanentemente?")) return;
    try {
      await invoke("delete_whatsapp_pedido", { id });
      loadPedidos();
    } catch (e) { alert("Error: " + e); }
  };

  const handleCobrar = async (pedido: WhatsappPedido) => {
    try {
      const adelanto = Number(pedido.adelanto_importe) || 0;
      let items = getItems(pedido.items);
      let total = pedido.total;
      if (adelanto > 0) {
        const resto = pedido.total - adelanto;
        if (!confirm(
          `Este encargo ya tiene un adelanto de ${adelanto.toFixed(2)} €${pedido.adelanto_fecha ? ` (pagado el ${pedido.adelanto_fecha})` : ""}.\n\nSe cobrará el RESTO: ${resto.toFixed(2)} €.\n¿Continuar?`
        )) return;
        items = [...items, {
          categoria: "Encargo",
          descripcion: `− Adelanto cobrado${pedido.adelanto_fecha ? ` (abonado el ${pedido.adelanto_fecha})` : ""}`,
          cantidad: 1,
          precio_unitario: -adelanto,
          subtotal: -adelanto,
          iva_porcentaje: 10,
        }];
        total = resto;
      }
      await invoke("update_whatsapp_pedido_estado", { id: pedido.id, estado: "cobrado", motivo: null });
      localStorage.setItem("pedido_cobrar", JSON.stringify({
        pedidoId: pedido.id,
        nombre: pedido.nombre_cliente,
        telefono: pedido.telefono,
        items,
        total,
        notas: pedido.notas,
        tipo: pedido.tipo || "pedido",
      }));
      window.location.href = "/caja";
    } catch (e) { alert("Error: " + e); }
  };

  const getItems = (itemsJson: string): TicketItem[] => {
    try { return JSON.parse(itemsJson); } catch { return []; }
  };

  const getColorByTipo = (tipo: string) => {
    switch (tipo) {
      case "encargo": return "bg-purple-100 text-purple-700";
      default: return "bg-blue-100 text-blue-700";
    }
  };

  const getColorByEstado = (estado: string) => {
    switch (estado) {
      case "confirmado": return "bg-green-100 text-green-700";
      case "cobrado": return "bg-blue-100 text-blue-700";
      case "cancelado": return "bg-red-100 text-red-700";
      default: return "bg-yellow-100 text-yellow-700";
    }
  };

  // Formulario manual
  const addItemManual = (platoId: number) => {
    const plato = platos.find(p => p.id === platoId);
    if (!plato) return;
    const cat = categorias.find(c => c.id === plato.categoria_id);
    let precio = (cat?.precio || 0) + (plato.plus || 0);
    // Si es encargo y la receta tiene precio_venta_entero, usar ese precio
    if (formTipo === 'encargo' && plato.precio_venta_entero) {
      precio = plato.precio_venta_entero;
    }
    setFormItems(prev => [...prev, { categoria: cat?.nombre || "", descripcion: plato.nombre, cantidad: 1, precio_unitario: precio, subtotal: precio, iva_porcentaje: plato.iva_porcentaje ?? 10, modificacion: "", precio_modificacion: 0 }]);
  };

  const updateItemCantidad = (index: number, cantidad: number) => {
    setFormItems(prev => prev.map((item, i) => {
      if (i !== index) return item;
      const newSubtotal = (item.precio_unitario * cantidad) + (item.precio_modificacion || 0);
      return { ...item, cantidad, subtotal: newSubtotal };
    }));
  };

  const updateItemModificacion = (index: number, modificacion: string) => {
    setFormItems(prev => prev.map((item, i) => {
      if (i !== index) return item;
      const newSubtotal = (item.precio_unitario * item.cantidad) + (item.precio_modificacion || 0);
      return { ...item, modificacion, subtotal: newSubtotal };
    }));
  };

  const updateItemPrecioMod = (index: number, precioMod: number) => {
    setFormItems(prev => prev.map((item, i) => {
      if (i !== index) return item;
      const newSubtotal = (item.precio_unitario * item.cantidad) + precioMod;
      return { ...item, precio_modificacion: precioMod, subtotal: newSubtotal };
    }));
  };

  const removeItem = (index: number) => {
    setFormItems(prev => prev.filter((_, i) => i !== index));
  };

  const formTotal = formItems.reduce((sum, item) => sum + (item.subtotal || 0), 0);

  // Buscador: cliente, teléfono, notas o platos del pedido
  const pedidosFiltrados = pedidos.filter(p => {
    if (!searchTerm) return true;
    const q = searchTerm.toLowerCase();
    if ((p.nombre_cliente || "").toLowerCase().includes(q)) return true;
    if ((p.telefono || "").toLowerCase().includes(q)) return true;
    if ((p.notas || "").toLowerCase().includes(q)) return true;
    return getItems(p.items).some(i => (i.descripcion || i.nombre || "").toLowerCase().includes(q));
  });

  const nombrePlato = (id: number | null) => (id ? platos.find(p => p.id === id)?.nombre ?? null : null);

  const addItemMenu = () => {
    if (!menuFecha) return;
    const partes = [nombrePlato(menuFecha.primero_id), nombrePlato(menuFecha.segundo_id), nombrePlato(menuFecha.postre_id)].filter(Boolean);
    if (partes.length === 0) { alert("El menú de ese día no tiene platos asignados"); return; }
    const precio = menuFecha.precio_base || 0;
    setFormItems(prev => [...prev, {
      categoria: "Menú del día",
      descripcion: `Menú: ${partes.join(" + ")}`,
      cantidad: 1,
      precio_unitario: precio,
      subtotal: precio,
      iva_porcentaje: 10,
      modificacion: "",
      precio_modificacion: 0,
    }]);
  };

  const openEditPedido = (pedido: WhatsappPedido) => {
    const parsed = getItems(pedido.items);
    setFormTipo((pedido.tipo === "encargo" ? "encargo" : "pedido") as "pedido" | "encargo");
    setFormNombre(pedido.nombre_cliente || "");
    setFormTelefono(pedido.telefono === "manual" ? "" : pedido.telefono);
    setFormNotas(pedido.notas || "");
    setFormFechaEntrega(pedido.fecha_entrega || "");
    setFormItems(parsed.map(it => {
      const precio = it.precio_unitario ?? it.precio ?? 0;
      const cantidad = it.cantidad || 1;
      return {
        categoria: it.categoria || "",
        descripcion: it.descripcion || it.nombre || "—",
        cantidad,
        precio_unitario: precio,
        subtotal: it.subtotal ?? precio * cantidad,
        iva_porcentaje: it.iva_porcentaje ?? 10,
        modificacion: it.modificacion || "",
        precio_modificacion: it.precio_modificacion || 0,
      };
    }));
    setEditandoId(pedido.id);
    setShowForm(true);
  };

  const handleCrearPedido = async () => {
    if (formItems.length === 0) { alert("Añade al menos un plato"); return; }
    const input = { telefono: formTelefono || "manual", nombre_cliente: formNombre || null, items: formItems, total: formTotal, notas: formNotas || null, tipo: formTipo, fecha_entrega: formFechaEntrega || null };
    try {
      if (editandoId != null) {
        await invoke("update_whatsapp_pedido_manual", { id: editandoId, input });
      } else {
        await invoke("create_whatsapp_pedido_manual", { input });
      }
      setShowForm(false);
      setEditandoId(null);
      setFormNombre(""); setFormTelefono(""); setFormItems([]); setFormNotas(""); setFormFechaEntrega("");
      loadPedidos();
    } catch (e) { alert("Error: " + e); }
  };

  return (
    <div className="p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-2xl font-bold text-gray-800 flex items-center gap-2">
          <ShoppingCart size={28} /> Pedidos
        </h2>
        <button onClick={() => { setShowForm(true); setFormFechaEntrega(hoyISO()); setEditandoId(null); }} className="flex items-center gap-2 bg-blue-600 text-white px-4 py-2 rounded-lg hover:bg-blue-700 transition-colors">
          <Plus size={18} /> Nuevo Pedido
        </button>
      </div>

      {/* Filtros */}
      <div className="bg-white rounded-xl border p-4 mb-4">
        <div className="flex flex-wrap gap-3 items-end">
          <div>
            <label className="block text-xs text-gray-500 mb-1">Estado</label>
            <div className="flex gap-1">
              {[{ key: "confirmado", label: "Confirmados" }, { key: "cobrado", label: "Cobrados" }, { key: "cancelado", label: "Cancelados" }, { key: "todos", label: "Todos" }].map(f => (
                <button key={f.key} onClick={() => setFiltroEstado(f.key)}
                  className={`px-2 py-1 rounded text-xs font-medium ${filtroEstado === f.key ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                  {f.label}
                </button>
              ))}
            </div>
          </div>
          <div>
            <label className="block text-xs text-gray-500 mb-1">Tipo</label>
            <div className="flex gap-1">
              {[{ key: "todos", label: "Todos" }, { key: "pedido", label: "Pedidos" }, { key: "encargo", label: "Encargos" }].map(f => (
                <button key={f.key} onClick={() => setFiltroTipo(f.key)}
                  className={`px-2 py-1 rounded text-xs font-medium ${filtroTipo === f.key ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600 hover:bg-gray-200"}`}>
                  {f.label}
                </button>
              ))}
            </div>
          </div>
          <div>
            <label className="block text-xs text-gray-500 mb-1">Desde</label>
            <DateInput value={fechaDesde} onChange={setFechaDesde} />
          </div>
          <div>
            <label className="block text-xs text-gray-500 mb-1">Hasta</label>
            <DateInput value={fechaHasta} onChange={setFechaHasta} />
          </div>
          <div className="w-64">
            <label className="block text-xs text-gray-500 mb-1">Buscar</label>
            <SearchBar value={searchTerm} onChange={setSearchTerm} placeholder="Cliente, teléfono o plato..." />
          </div>
          {(fechaDesde || fechaHasta) && (
            <button onClick={() => { setFechaDesde(""); setFechaHasta(""); }} className="text-xs text-blue-600 hover:underline">Limpiar</button>
          )}
        </div>
      </div>

      {/* Lista de pedidos */}
      <div className="space-y-3">
        {loading ? (
          <div className="text-center text-gray-500 py-8">Cargando...</div>
        ) : pedidosFiltrados.length === 0 ? (
          <div className="text-center text-gray-400 py-8">
            <ShoppingCart size={48} className="mx-auto mb-2 opacity-30" />
            <p>No hay pedidos con estos filtros</p>
          </div>
        ) : (
          pedidosFiltrados.map(pedido => {
            const items = getItems(pedido.items);
            const isExpanded = pedidoExpandido === pedido.id;
            return (
              <div key={pedido.id} className={`bg-white rounded-xl border overflow-hidden ${pedido.estado === "pendiente" ? "border-yellow-300 shadow-sm" : "border-gray-200"}`}>
                <div onClick={() => setPedidoExpandido(isExpanded ? null : pedido.id)}
                  className="flex items-center gap-3 px-4 py-3 cursor-pointer hover:bg-gray-50">
                  <div className="flex-1">
                    <div className="flex items-center gap-2 mb-1">
                      <span className={`inline-block px-2 py-0.5 rounded-full text-xs font-medium ${getColorByTipo(pedido.tipo)}`}>
                        {pedido.tipo === "encargo" ? "📦 Encargo" : "🛒 Pedido"}
                      </span>
                      <span className={`inline-block px-2 py-0.5 rounded-full text-xs font-medium ${getColorByEstado(pedido.estado)}`}>
                        {pedido.estado}
                      </span>
                      {Number(pedido.adelanto_importe) > 0 && (
                        <span className="inline-block px-2 py-0.5 rounded-full text-xs font-medium bg-amber-100 text-amber-700" title="Adelanto ya pagado">
                          ⏩ {Number(pedido.adelanto_importe).toFixed(2)} €{pedido.adelanto_fecha ? ` (${pedido.adelanto_fecha})` : ""}
                        </span>
                      )}
                      {pedido.tipo === "manual" && (
                        <span className="inline-block px-2 py-0.5 rounded-full text-xs font-medium bg-gray-100 text-gray-600">📝 Manual</span>
                      )}
                    </div>
                    <div className="text-sm text-gray-800 font-medium">{pedido.nombre_cliente || pedido.telefono}</div>
                    <div className="text-xs text-gray-500 mt-0.5">
                      {pedido.created_at} · {items.length} artículo(s)
                      {pedido.fecha_entrega && ` · Entrega: ${pedido.fecha_entrega}`}
                    </div>
                  </div>
                  <div className="text-right flex items-center gap-2">
                    <div className="font-bold text-gray-800">{pedido.total.toFixed(2)} €</div>
                    {pedido.estado !== "cobrado" && (
                      <button onClick={(e) => { e.stopPropagation(); openEditPedido(pedido); }}
                        className="p-1.5 text-gray-400 hover:text-blue-600 rounded-lg hover:bg-blue-50" title="Editar pedido">
                        <Pencil size={14} />
                      </button>
                    )}
                    {pedido.estado === "confirmado" && (
                      <div className="flex gap-1">
                        {pedido.tipo === "encargo" && (
                          <button onClick={(e) => { e.stopPropagation(); openAdelanto(pedido); }}
                            className="p-1.5 bg-amber-100 text-amber-700 rounded-lg hover:bg-amber-200" title="Registrar adelanto">
                            <Banknote size={14} />
                          </button>
                        )}
                        <button onClick={(e) => { e.stopPropagation(); handleCobrar(pedido); }}
                          className="p-1.5 bg-blue-100 text-blue-700 rounded-lg hover:bg-blue-200" title="Cobrar">
                          <CreditCard size={14} />
                        </button>
                        <button onClick={(e) => { e.stopPropagation(); handleDelete(pedido.id); }}
                          className="p-1.5 text-gray-400 hover:text-red-600 rounded-lg hover:bg-red-50" title="Eliminar">
                          <Trash2 size={14} />
                        </button>
                      </div>
                    )}
                    {pedido.estado !== "pendiente" && pedido.estado !== "confirmado" && (
                      <button onClick={(e) => { e.stopPropagation(); handleDelete(pedido.id); }}
                        className="p-1.5 text-gray-400 hover:text-red-600 rounded-lg hover:bg-red-50" title="Eliminar">
                        <Trash2 size={14} />
                      </button>
                    )}
                  </div>
                </div>

                {isExpanded && (
                  <div className="bg-gray-50 px-4 py-3 border-t">
                    <table className="w-full text-sm">
                      <thead>
                        <tr className="text-xs text-gray-500">
                          <th className="text-left pb-1">Categoría</th>
                          <th className="text-left pb-1">Plato</th>
                          <th className="text-center pb-1">Uds</th>
                          <th className="text-right pb-1">Precio</th>
                          <th className="text-right pb-1">Ajuste</th>
                          <th className="text-right pb-1">Subtotal</th>
                        </tr>
                      </thead>
                      <tbody>
                        {items.map((item, i) => (
                          <tr key={i} className="border-t border-gray-200">
                            <td className="py-1.5"><span className="inline-block px-1.5 py-0.5 bg-blue-100 text-blue-700 rounded text-xs">{item.categoria || "—"}</span></td>
                            <td className="py-1.5 text-gray-800">
                              {item.descripcion || item.nombre || "—"}
                              {item.modificacion && <div className="text-xs text-orange-600 italic">📝 {item.modificacion}</div>}
                            </td>
                            <td className="py-1.5 text-center text-gray-600">{item.cantidad || 1}</td>
                            <td className="py-1.5 text-right text-gray-600 font-mono">{(item.precio_unitario ?? item.precio ?? 0).toFixed(2)} €</td>
                            <td className="py-1.5 text-right font-mono text-xs">
                              {item.precio_modificacion ? (
                                <span className={item.precio_modificacion > 0 ? "text-red-600" : "text-green-600"}>
                                  {item.precio_modificacion > 0 ? "+" : ""}{item.precio_modificacion.toFixed(2)} €
                                </span>
                              ) : "—"}
                            </td>
                            <td className="py-1.5 text-right font-mono font-medium">{(item.subtotal ?? item.precio_unitario ?? 0).toFixed(2)} €</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                    {pedido.notas && <p className="mt-2 text-xs text-gray-400 italic">📝 {pedido.notas}</p>}
                    {pedido.motivo_cancelacion && <p className="mt-2 text-xs text-red-500 italic">❌ Motivo cancelación: {pedido.motivo_cancelacion}</p>}
                    <div className="text-xs text-gray-400 mt-1">Tel: {pedido.telefono}</div>
                    {Number(pedido.adelanto_importe) > 0 && (
                      <div className="text-xs text-amber-700 mt-1 font-medium">
                        ⏩ Adelanto: {Number(pedido.adelanto_importe).toFixed(2)} €{pedido.adelanto_fecha ? ` pagado el ${pedido.adelanto_fecha}` : ""} · Resto por cobrar: {(pedido.total - Number(pedido.adelanto_importe)).toFixed(2)} €
                      </div>
                    )}
                  </div>
                )}
              </div>
            );
          })
        )}
      </div>

      {/* Modal Adelanto */}
      {showAdelanto && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
          <div className="bg-white rounded-xl shadow-xl w-full max-w-md p-6">
            <h3 className="text-lg font-semibold mb-1">Adelanto de encargo</h3>
            <p className="text-sm text-gray-500 mb-4">
              {showAdelanto.nombre_cliente || showAdelanto.telefono} · Total {showAdelanto.total.toFixed(2)} €
              {Number(showAdelanto.adelanto_importe) > 0 && <> · Ya adelantado {Number(showAdelanto.adelanto_importe).toFixed(2)} €</>}
            </p>
            <div className="space-y-3 mb-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">Importe a abonar (€)</label>
                <input type="number" step="0.01" min="0" value={adelantoImporte}
                  onChange={(e) => setAdelantoImporte(e.target.value)}
                  className="w-full border border-gray-300 rounded-lg px-3 py-2" autoFocus />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">Fecha de pago</label>
                <DateInput value={adelantoFecha} onChange={setAdelantoFecha} />
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">Método de pago</label>
                <div className="flex gap-2">
                  {[{ k: "efectivo", l: "Efectivo" }, { k: "tarjeta", l: "Tarjeta" }].map(m => (
                    <button key={m.k} type="button" onClick={() => setAdelantoPago(m.k as "efectivo" | "tarjeta")}
                      className={`px-4 py-2 rounded-lg text-sm font-medium ${adelantoPago === m.k ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-700 border"}`}>
                      {m.l}
                    </button>
                  ))}
                </div>
              </div>
            </div>
            <p className="text-xs text-gray-500 mb-4">
              Se creará un ticket con fecha {adelantoFecha}: aparecerá en los ingresos de ese día y el resto se cobrará al entregar.
            </p>
            <div className="flex gap-3 justify-end">
              <button onClick={() => setShowAdelanto(null)} className="px-4 py-2 border rounded-lg hover:bg-gray-50">Volver</button>
              <button onClick={confirmarAdelanto} className="px-4 py-2 bg-amber-600 text-white rounded-lg hover:bg-amber-700">Registrar adelanto</button>
            </div>
          </div>
        </div>
      )}

      {/* Modal Nuevo Pedido */}
      {showForm && (
        <div className="fixed inset-0 bg-black/40 flex items-center justify-center z-50 p-4">
          <div className="bg-white rounded-xl shadow-xl w-full max-w-2xl max-h-[90vh] flex flex-col">
            <div className="flex items-center justify-between px-6 py-4 border-b">
              <h2 className="text-lg font-semibold">{editandoId != null ? "Editar pedido" : "Nuevo Pedido"}</h2>
              <button onClick={() => { setShowForm(false); setEditandoId(null); }} className="p-1 hover:bg-gray-100 rounded-lg"><X size={20} /></button>
            </div>
            <div className="flex-1 overflow-auto p-6 space-y-4">
              <div className="flex gap-2">
                <button onClick={() => setFormTipo("pedido")} className={`px-4 py-2 rounded-lg text-sm font-medium ${formTipo === "pedido" ? "bg-blue-600 text-white" : "bg-gray-100 text-gray-600"}`}>🛒 Pedido</button>
                <button onClick={() => setFormTipo("encargo")} className={`px-4 py-2 rounded-lg text-sm font-medium ${formTipo === "encargo" ? "bg-purple-600 text-white" : "bg-gray-100 text-gray-600"}`}>📦 Encargo</button>
              </div>
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">Nombre del cliente</label>
                  <input value={formNombre} onChange={(e) => setFormNombre(e.target.value)} placeholder="Nombre" className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm" />
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">Teléfono</label>
                  <input value={formTelefono} onChange={(e) => setFormTelefono(e.target.value)} placeholder="600 123 456" className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm" />
                </div>
              </div>
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  {formTipo === "encargo" ? "Fecha de entrega" : "Fecha del pedido"}
                </label>
                <DateInput value={formFechaEntrega} onChange={setFormFechaEntrega} />
              </div>
              {formFechaEntrega && formTipo === "pedido" && (
                <div className={`rounded-lg border p-3 ${menuFecha ? "bg-green-50 border-green-200" : "bg-gray-50 border-gray-200"}`}>
                  {menuFecha ? (
                    <>
                      <div className="flex items-center justify-between gap-3">
                        <div className="text-sm">
                          <span className="font-semibold text-green-800">Menú del día</span>
                          <span className="text-gray-500 ml-2">
                            {formFechaEntrega.split("-").reverse().join("/")}
                          </span>
                          <div className="text-gray-700 mt-1">
                            {[nombrePlato(menuFecha.primero_id), nombrePlato(menuFecha.segundo_id), nombrePlato(menuFecha.postre_id)]
                              .filter(Boolean)
                              .join(" + ") || "Sin platos asignados"}
                          </div>
                        </div>
                        <div className="text-right">
                          <div className="font-bold text-gray-800 mb-1">{(menuFecha.precio_base || 0).toFixed(2)} €</div>
                          <button
                            onClick={addItemMenu}
                            className="px-3 py-1.5 bg-green-600 text-white text-sm rounded-lg hover:bg-green-700"
                          >
                            Añadir menú
                          </button>
                        </div>
                      </div>
                    </>
                  ) : (
                    <p className="text-sm text-gray-400">No hay menú del día configurado para esta fecha (o está marcado como cerrado)</p>
                  )}
                </div>
              )}
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">Añadir plato</label>
                <SearchableSelect
                  options={platos
                    .filter(p => {
                      const tipo = p.tipo_receta ?? "pedido";
                      if (formTipo === "encargo") return (tipo === "encargo" || tipo === "ambos") && p.precio_venta_entero != null;
                      return tipo === "pedido" || tipo === "ambos" || tipo === null;
                    })
                    .map(p => {
                      const cat = categorias.find(c => c.id === p.categoria_id);
                      const precio = formTipo === "encargo" && p.precio_venta_entero
                        ? p.precio_venta_entero
                        : (cat?.precio || 0) + (p.plus || 0);
                      return { value: p.id, label: `${p.nombre} (${cat?.nombre || ""}) - ${precio.toFixed(2)}€` };
                    })}
                  value={0} onChange={(val) => { if (val) addItemManual(val); }} placeholder="Seleccionar plato..." />
              </div>
              {formItems.length > 0 && (
                <div className="space-y-3">
                  {formItems.map((item, i) => (
                    <div key={i} className="border rounded-lg p-3 bg-gray-50">
                      <div className="flex items-center gap-2 mb-2">
                        <span className="text-xs bg-blue-100 text-blue-700 px-1.5 py-0.5 rounded">{item.categoria}</span>
                        <span className="font-medium text-sm flex-1">{item.descripcion}</span>
                        <span className="font-mono text-sm">{item.precio_unitario.toFixed(2)} €</span>
                        <button onClick={() => removeItem(i)} className="text-red-400 hover:text-red-600"><X size={14} /></button>
                      </div>
                      <div className="flex items-center gap-3">
                        <div className="flex items-center gap-1">
                          <label className="text-xs text-gray-500">Uds:</label>
                          <input type="number" min="1" value={item.cantidad} onChange={(e) => updateItemCantidad(i, parseInt(e.target.value) || 1)} className="w-16 border rounded px-2 py-1 text-center text-sm" />
                        </div>
                        <div className="flex-1">
                          <input type="text" value={item.modificacion || ""} onChange={(e) => updateItemModificacion(i, e.target.value)} placeholder="Modificación (ej: sin frutos secos, añadir nata...)" className="w-full border rounded px-2 py-1 text-xs" />
                        </div>
                        <div className="flex items-center gap-1">
                          <label className="text-xs text-gray-500">Ajuste €:</label>
                          <input type="number" step="0.01" value={item.precio_modificacion || 0} onChange={(e) => updateItemPrecioMod(i, parseFloat(e.target.value) || 0)} className="w-20 border rounded px-2 py-1 text-center text-sm" />
                        </div>
                      </div>
                      <div className="flex justify-end mt-1">
                        <span className="text-sm font-mono">Subtotal: <b>{item.subtotal.toFixed(2)} €</b></span>
                      </div>
                    </div>
                  ))}
                  <div className="flex justify-end bg-gray-50 rounded-lg p-3 font-bold">
                    <span>Total: {formTotal.toFixed(2)} €</span>
                  </div>
                </div>
              )}
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">Notas</label>
                <textarea value={formNotas} onChange={(e) => setFormNotas(e.target.value)} placeholder="Notas adicionales..." className="w-full border border-gray-300 rounded-lg px-3 py-2 text-sm h-16" />
              </div>
            </div>
            <div className="flex gap-3 justify-end px-6 py-4 border-t bg-gray-50 rounded-b-xl">
              <button onClick={() => { setShowForm(false); setEditandoId(null); }} className="px-4 py-2 border rounded-lg hover:bg-gray-50">Cancelar</button>
              <button onClick={handleCrearPedido} disabled={formItems.length === 0} className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-40 font-medium">
                {editandoId != null ? "Guardar cambios" : `Crear pedido (${formTotal.toFixed(2)} €)`}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
