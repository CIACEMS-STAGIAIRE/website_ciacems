<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import gsap from 'gsap'

const shell = ref<HTMLDivElement>()
const host = ref<HTMLDivElement>()
const ready = ref(false)
const failed = ref(false)
const paused = ref(false)
const labels = [
  { id: 'applications', name: 'Applications' },
  { id: 'donnees', name: 'Données' },
  { id: 'redis', name: 'Redis' },
  { id: 'celery', name: 'Celery' },
  { id: 'repartiteur', name: 'Répartiteur' },
  { id: 'infrastructure', name: 'Infrastructure' },
  { id: 'orchestrateur', name: 'Orchestrateur' },
  { id: 'securite', name: 'Sécurité' }
] as const

const labelEls: Record<string, HTMLElement | null> = {
  applications: null, donnees: null, redis: null, celery: null, repartiteur: null, infrastructure: null, orchestrateur: null, securite: null
}
function bindLabel(id: string, el: Element | null) { labelEls[id] = el as HTMLElement | null }

let cleanup = () => {}
let syncMotion = () => {}
function toggle() { paused.value = !paused.value; syncMotion() }

onMounted(async () => {
  if (!host.value || !shell.value) return
  const el: HTMLDivElement = host.value
  const root: HTMLDivElement = shell.value
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)')
  const fine = window.matchMedia('(hover: hover) and (pointer: fine)')
  let disposed = false
  cleanup = () => { disposed = true }
  const THREE = await import('three')
  if (disposed) return

  let renderer: InstanceType<typeof THREE.WebGLRenderer>
  try {
    renderer = new THREE.WebGLRenderer({ alpha: true, antialias: devicePixelRatio < 2, powerPreference: 'low-power' })
  } catch {
    failed.value = true
    return
  }
  const narrow = () => el.getBoundingClientRect().width < 520
  renderer.setPixelRatio(Math.min(devicePixelRatio || 1, narrow() ? 1.25 : 1.5))
  renderer.setClearColor(0x000000, 0)
  renderer.domElement.style.pointerEvents = 'none'
  renderer.domElement.style.touchAction = 'pan-y'
  el.appendChild(renderer.domElement)

  const scene = new THREE.Scene()
  const camera = new THREE.PerspectiveCamera(28, 1, 0.1, 80)
  const system = new THREE.Group()
  scene.add(system)

  function sceneThemeLight() {
    const forced = document.documentElement.dataset.theme
    if (forced === 'light') return true
    if (forced === 'dark') return false
    return window.matchMedia('(prefers-color-scheme: light)').matches
  }
  const lightScene = sceneThemeLight()
  const blue = lightScene ? 0x2880c0 : 0x4a8ec4
  const gold = lightScene ? 0xe8a800 : 0xe8a820
  const navy = lightScene ? 0x1a5684 : 0x1a5684
  const panel = lightScene ? 0x2a78a8 : 0x22689c
  const materials: InstanceType<typeof THREE.Material>[] = []
  const geometries: InstanceType<typeof THREE.BufferGeometry>[] = []

  function track<T extends InstanceType<typeof THREE.Material>>(material: T) { materials.push(material); return material }
  function fill(color: number, opacity = 0) {
    return track(new THREE.MeshBasicMaterial({ color, transparent: true, opacity, polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 }))
  }
  function stroke(color: number, opacity = 0) {
    return track(new THREE.LineBasicMaterial({ color, transparent: true, opacity }))
  }

  function edgedBox(w: number, h: number, d: number, color: number, line: number) {
    const geometry = new THREE.BoxGeometry(w, h, d)
    geometries.push(geometry)
    const group = new THREE.Group()
    group.add(new THREE.Mesh(geometry, fill(color)))
    const edges = new THREE.EdgesGeometry(geometry)
    geometries.push(edges)
    group.add(new THREE.LineSegments(edges, stroke(line)))
    return group
  }

  const apps = new THREE.Group()
  apps.position.set(-0.92, 0, 0.02)
  const appPlate = edgedBox(1.05, 0.025, 0.78, 0x10283c, blue)
  appPlate.position.y = 0.012
  const web = edgedBox(0.72, 0.74, 0.06, panel, blue)
  web.position.set(0.02, 0.48, -0.22)
  web.rotation.y = 0.42
  const webBar = edgedBox(0.72, 0.045, 0.07, gold, gold)
  webBar.position.set(0, 0.3, 0)
  web.add(webBar)
  const mobile = edgedBox(0.26, 0.7, 0.05, navy, blue)
  mobile.position.set(-0.34, 0.44, 0.24)
  mobile.rotation.y = 0.25
  const tool = edgedBox(0.5, 0.4, 0.05, panel, blue)
  tool.position.set(0.3, 0.28, 0.22)
  tool.rotation.y = 0.55
  const toolMark = edgedBox(0.1, 0.1, 0.06, gold, gold)
  toolMark.position.set(0.12, -0.02, 0.01)
  tool.add(toolMark)
  apps.add(appPlate, web, mobile, tool)
  const appAnchor = new THREE.Object3D()
  appAnchor.position.set(0, 1.02, -0.16)
  apps.add(appAnchor)

  const data = new THREE.Group()
  data.position.set(0, 0, -0.12)
  for (let i = 0; i < 5; i++) {
    const geometry = new THREE.CylinderGeometry(0.28, 0.28, 0.06, 24)
    geometries.push(geometry)
    const disk = new THREE.Mesh(geometry, fill(i === 4 ? 0x1a4d72 : navy))
    disk.position.y = 0.08 + i * 0.13
    const edges = new THREE.EdgesGeometry(geometry)
    geometries.push(edges)
    disk.add(new THREE.LineSegments(edges, stroke(i === 4 ? gold : blue)))
    data.add(disk)
  }
  const dataAnchor = new THREE.Object3D()
  dataAnchor.position.set(0, 0.86, 0)
  data.add(dataAnchor)

  const redis = new THREE.Group()
  redis.position.set(0.52, 0, -0.62)
  const cacheGeometry = new THREE.CylinderGeometry(0.14, 0.14, 0.72, 18)
  geometries.push(cacheGeometry)
  const cache = new THREE.Mesh(cacheGeometry, fill(navy))
  cache.position.y = 0.4
  const cacheEdges = new THREE.EdgesGeometry(cacheGeometry)
  geometries.push(cacheEdges)
  cache.add(new THREE.LineSegments(cacheEdges, stroke(gold)))
  const cacheBand = edgedBox(0.3, 0.035, 0.3, gold, gold)
  cacheBand.position.y = 0.4
  redis.add(cache, cacheBand)
  const redisAnchor = new THREE.Object3D()
  redisAnchor.position.set(0, 0.88, 0)
  redis.add(redisAnchor)

  const celery = new THREE.Group()
  celery.position.set(-0.02, 0, 0.68)
  const queue = edgedBox(0.72, 0.02, 0.28, 0x10283c, blue)
  queue.position.y = 0.01
  celery.add(queue)
  ;[-0.22, 0, 0.22].forEach(x => {
    const worker = edgedBox(0.16, 0.46, 0.12, navy, blue)
    worker.position.set(x, 0.26, 0)
    const mark = edgedBox(0.07, 0.07, 0.13, gold, gold)
    mark.position.set(0, 0.08, 0)
    worker.add(mark)
    celery.add(worker)
  })
  const celeryAnchor = new THREE.Object3D()
  celeryAnchor.position.set(0, 0.62, 0)
  celery.add(celeryAnchor)

  const balancer = new THREE.Group()
  balancer.position.set(0.98, 0, 0.58)
  const gate = edgedBox(0.82, 0.34, 0.07, panel, gold)
  gate.position.y = 0.28
  gate.rotation.y = -0.35
  ;[-0.24, 0, 0.24].forEach(x => {
    const outlet = edgedBox(0.08, 0.08, 0.08, gold, gold)
    outlet.position.set(x, -0.02, 0.04)
    gate.add(outlet)
  })
  balancer.add(gate)
  const balancerAnchor = new THREE.Object3D()
  balancerAnchor.position.set(0, 0.58, 0)
  balancer.add(balancerAnchor)

  const infra = new THREE.Group()
  infra.position.set(1.08, 0, -0.18)
  const plate = edgedBox(1.08, 0.025, 0.62, 0x10283c, blue)
  plate.position.y = 0.012
  infra.add(plate)
  ;[-0.32, 0, 0.32].forEach((x, index) => {
    const server = edgedBox(0.24, 0.68, 0.24, index === 1 ? panel : navy, blue)
    server.position.set(x, 0.37, 0)
    const slot = edgedBox(0.13, 0.022, 0.02, gold, gold)
    slot.position.set(0, 0.12, 0.13)
    server.add(slot)
    infra.add(server)
  })
  const infraAnchor = new THREE.Object3D()
  infraAnchor.position.set(0.05, 0.86, 0)
  infra.add(infraAnchor)

  const orchestrator = new THREE.Group()
  orchestrator.position.set(1.18, 0, -0.78)
  const core = edgedBox(0.22, 0.28, 0.22, panel, gold)
  core.position.y = 0.42
  orchestrator.add(core)
  ;[[0.3, 0.32, 0.06], [-0.28, 0.3, 0.08], [0.04, 0.58, -0.22], [0.08, 0.24, 0.28]].forEach(point => {
    const node = edgedBox(0.12, 0.16, 0.12, navy, blue)
    node.position.set(point[0], point[1], point[2])
    orchestrator.add(node)
  })
  const orchestratorAnchor = new THREE.Object3D()
  orchestratorAnchor.position.set(0, 0.78, 0)
  orchestrator.add(orchestratorAnchor)

  const security = new THREE.Group()
  const shieldShape = new THREE.Shape()
  shieldShape.moveTo(0, 0.46)
  shieldShape.lineTo(0.34, 0.26)
  shieldShape.lineTo(0.34, -0.02)
  shieldShape.quadraticCurveTo(0.34, -0.36, 0, -0.5)
  shieldShape.quadraticCurveTo(-0.34, -0.36, -0.34, -0.02)
  shieldShape.lineTo(-0.34, 0.26)
  shieldShape.closePath()
  const shieldGeometry = new THREE.ExtrudeGeometry(shieldShape, { depth: 0.045, bevelEnabled: false })
  shieldGeometry.center()
  geometries.push(shieldGeometry)
  const shield = new THREE.Mesh(shieldGeometry, fill(navy))
  const shieldEdges = new THREE.EdgesGeometry(shieldGeometry)
  geometries.push(shieldEdges)
  security.add(shield, new THREE.LineSegments(shieldEdges, stroke(gold)))
  const ridge = edgedBox(0.035, 0.42, 0.05, gold, gold)
  security.add(ridge)
  security.position.set(-0.05, 0.46, 1.18)
  security.scale.set(0.7, 0.98, 0.7)
  const securityAnchor = new THREE.Object3D()
  securityAnchor.position.set(0, -0.58, 0.02)
  security.add(securityAnchor)

  const ring = new THREE.EllipseCurve(0.08, 0.02, 1.62, 1.38, 0, Math.PI * 2, false, 0)
  const boundaryGeometry = new THREE.BufferGeometry().setFromPoints(ring.getPoints(72).map(point => new THREE.Vector3(point.x, 0.02, point.y)))
  geometries.push(boundaryGeometry)
  const boundary = new THREE.LineLoop(boundaryGeometry, stroke(blue))
  system.add(apps, data, redis, celery, balancer, infra, orchestrator, security, boundary)

  const beadGeometry = new THREE.SphereGeometry(0.03, 10, 10)
  geometries.push(beadGeometry)
  function arc(a: InstanceType<typeof THREE.Vector3>, b: InstanceType<typeof THREE.Vector3>, lift: number, color: number, phase: number) {
    const mid = a.clone().lerp(b, 0.5)
    mid.y += lift
    const curve = new THREE.CatmullRomCurve3([a.clone(), mid, b.clone()])
    const points = curve.getPoints(28)
    const geometry = new THREE.BufferGeometry().setFromPoints(points)
    geometries.push(geometry)
    geometry.setDrawRange(0, 0)
    const material = track(new THREE.LineDashedMaterial({ color, transparent: true, opacity: 0, dashSize: 0.07, gapSize: 0.05 }))
    const line = new THREE.Line(geometry, material)
    line.computeLineDistances()
    const beads = [0, 0.5].map(() => {
      const bead = new THREE.Mesh(beadGeometry, fill(color, 1))
      bead.visible = false
      return bead
    })
    system.add(line, ...beads)
    return { line, material, curve, count: points.length, beads, phase }
  }

  const hub = new THREE.Vector3(0, 0.48, -0.12)
  const gatePoint = new THREE.Vector3(0.98, 0.32, 0.58)
  const links = [
    arc(new THREE.Vector3(-1.02, 0.52, -0.16), hub, 0.32, gold, 0),
    arc(new THREE.Vector3(-1.38, 0.46, 0.28), hub, 0.24, blue, 0.18),
    arc(hub, new THREE.Vector3(0.52, 0.48, -0.62), 0.22, gold, 0.06),
    arc(new THREE.Vector3(0.52, 0.36, -0.62), new THREE.Vector3(-0.02, 0.32, 0.68), 0.26, blue, 0.22),
    arc(new THREE.Vector3(-0.02, 0.32, 0.68), hub, 0.2, blue, 0.4),
    arc(hub, gatePoint, 0.24, gold, 0.12),
    arc(gatePoint, new THREE.Vector3(0.76, 0.4, -0.18), 0.16, blue, 0.28),
    arc(gatePoint, new THREE.Vector3(1.08, 0.42, -0.18), 0.18, blue, 0.46),
    arc(gatePoint, new THREE.Vector3(1.4, 0.4, -0.18), 0.16, blue, 0.62),
    arc(new THREE.Vector3(1.18, 0.48, -0.78), new THREE.Vector3(1.08, 0.5, -0.18), 0.2, gold, 0.34)
  ]

  const anchors: Record<string, InstanceType<typeof THREE.Object3D>> = {
    applications: appAnchor, donnees: dataAnchor, redis: redisAnchor, celery: celeryAnchor, repartiteur: balancerAnchor, infrastructure: infraAnchor, orchestrateur: orchestratorAnchor, securite: securityAnchor
  }
  const labelShift: Record<string, string> = {
    applications: 'translate(-50%, -130%)',
    donnees: 'translate(-50%, -130%)',
    redis: 'translate(-50%, -130%)',
    celery: 'translate(-50%, -130%)',
    repartiteur: 'translate(-50%, -130%)',
    infrastructure: 'translate(-72%, -130%)',
    orchestrateur: 'translate(-88%, -130%)',
    securite: 'translate(-50%, 8px)'
  }
  const labelWidth: Record<string, number> = {
    applications: 112, donnees: 86, redis: 62, celery: 72, repartiteur: 108, infrastructure: 128, orchestrateur: 132, securite: 86
  }
  const projected = new THREE.Vector3()
  function project() {
    const { width, height } = el.getBoundingClientRect()
    if (!width || !height) return
    const compact = width < 520
    for (const item of labels) {
      const node = labelEls[item.id]
      const anchor = anchors[item.id]
      if (!node || !anchor) continue
      anchor.getWorldPosition(projected)
      projected.project(camera)
      const span = labelWidth[item.id]
      const edge = item.id === 'infrastructure' || item.id === 'orchestrateur'
      const shift = edge && compact ? 1 : edge ? (item.id === 'orchestrateur' ? 0.88 : 0.72) : 0.5
      let x = (projected.x * 0.5 + 0.5) * width
      let y = (-projected.y * 0.5 + 0.5) * height
      x = Math.min(Math.max(x, 8 + span * shift), width - 8 - span * (1 - shift))
      const below = item.id === 'securite'
      y = Math.min(Math.max(y, below ? 8 : 22), height - (below ? 36 : 8))
      node.style.left = `${x}px`
      node.style.top = `${y}px`
      node.style.transform = edge && compact ? 'translate(-100%, -130%)' : labelShift[item.id]
    }
  }

  const groups = [apps, data, redis, celery, balancer, infra, orchestrator, security]
  groups.forEach(group => { group.userData.baseY = group.position.y; group.position.y -= 0.4 })
  const intro = gsap.timeline({ paused: true })
  groups.forEach((group, index) => {
    const mats: InstanceType<typeof THREE.Material>[] = []
    group.traverse(child => {
      const mesh = child as InstanceType<typeof THREE.Mesh>
      if (!mesh.material) return
      mats.push(...(Array.isArray(mesh.material) ? mesh.material : [mesh.material]))
    })
    intro.to(group.position, { y: group.userData.baseY, duration: 0.65, ease: 'power2.out' }, index * 0.1)
    if (mats.length) {
      const fade = { opacity: 0 }
      intro.to(fade, {
        opacity: 1, duration: 0.5, ease: 'power1.out',
        onUpdate: () => mats.forEach(material => { material.opacity = fade.opacity })
      }, index * 0.1)
    }
  })
  links.forEach((link, index) => {
    const state = { n: 0 }
    intro.to(link.material, { opacity: 0.9, duration: 0.2 }, 0.4 + index * 0.06)
    intro.to(state, {
      n: link.count, duration: 0.45, ease: 'power1.inOut',
      onUpdate: () => link.line.geometry.setDrawRange(0, Math.ceil(state.n))
    }, 0.4 + index * 0.06)
  })
  const labelNodes = () => labels.map(item => labelEls[item.id]).filter((node): node is HTMLElement => !!node)
  intro.to(boundary.material, { opacity: 0.55, duration: 0.5, ease: 'power1.out' }, 0.2)
  intro.call(() => { labelNodes().forEach(node => gsap.to(node, { opacity: 1, duration: 0.35, ease: 'power1.out' })) }, undefined, 0.85)
  intro.eventCallback('onComplete', () => {
    materials.forEach(material => { material.opacity = 1 })
    boundary.material.opacity = 0.55
    links.forEach(link => { link.material.opacity = 0.9; link.beads.forEach(bead => { bead.visible = !reduced.matches }) })
  })

  let visible = true
  let elapsed = 0
  let spin = 0
  let px = 0
  let py = 0
  let ox = 0
  let oy = 0
  function onTick(_time: number, deltaMs: number) {
    const dt = Math.min(deltaMs / 1000, 0.05)
    elapsed += dt
    ox += (px - ox) * 0.05
    oy += (py - oy) * 0.05
    spin += dt * 0.18
    if (intro.progress() === 1) {
      links.forEach(link => {
        link.beads.forEach((bead, index) => {
          const u = (elapsed * 0.3 + link.phase + index * 0.5) % 1
          bead.position.copy(link.curve.getPoint(u < 0 ? u + 1 : u))
        })
      })
    }
    system.rotation.y = spin + ox * 0.05
    system.rotation.x = oy * 0.025
    renderer.render(scene, camera)
    project()
  }

  function resize() {
    const { width, height } = el.getBoundingClientRect()
    if (!width || !height) return
    const compact = width < 520
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, compact ? 1.25 : 1.5))
    renderer.setSize(width, height, false)
    camera.aspect = width / Math.max(height, 1)
    camera.fov = compact ? 40 : 36
    camera.position.set(compact ? 1.35 : 1.55, compact ? 2.45 : 2.25, compact ? 4.9 : 4.35)
    camera.lookAt(0.05, 0.42, 0)
    system.position.set(0, 0, 0)
    system.scale.setScalar(compact ? 0.88 : 1)
    camera.updateProjectionMatrix()
    renderer.render(scene, camera)
    project()
  }

  syncMotion = () => {
    const allow = visible && !document.hidden && !reduced.matches && !paused.value
    gsap.ticker.remove(onTick)
    if (allow) {
      intro.resume()
      gsap.ticker.add(onTick)
    } else {
      intro.pause()
      renderer.render(scene, camera)
      project()
    }
  }

  const observer = new ResizeObserver(resize)
  observer.observe(el)
  const intersection = new IntersectionObserver(([entry]) => {
    visible = entry?.isIntersecting ?? false
    syncMotion()
  }, { threshold: 0.05 })
  intersection.observe(el)

  function onPointer(event: PointerEvent) {
    if (!fine.matches || reduced.matches || paused.value) return
    const box = root.getBoundingClientRect()
    px = (event.clientX - box.left) / box.width - 0.5
    py = (event.clientY - box.top) / box.height - 0.5
  }
  function onPointerLeave() { px = 0; py = 0 }
  root.addEventListener('pointermove', onPointer)
  root.addEventListener('pointerleave', onPointerLeave)
  document.addEventListener('visibilitychange', syncMotion)
  reduced.addEventListener('change', syncMotion)
  const lost = (event: Event) => { event.preventDefault(); gsap.ticker.remove(onTick); ready.value = false; failed.value = true }
  renderer.domElement.addEventListener('webglcontextlost', lost)

  if (reduced.matches) {
    intro.progress(1)
    links.forEach(link => link.line.geometry.setDrawRange(0, link.count))
    materials.forEach(material => { material.opacity = 1 })
    boundary.material.opacity = 0.55
    links.forEach(link => { link.material.opacity = 0.9; link.beads.forEach(bead => { bead.visible = false }) })
    labelNodes().forEach(node => { node.style.opacity = '1' })
    security.position.y = security.userData.baseY
  } else intro.play()

  ready.value = true
  resize()
  syncMotion()

  cleanup = () => {
    disposed = true
    gsap.ticker.remove(onTick)
    intro.kill()
    observer.disconnect()
    intersection.disconnect()
    root.removeEventListener('pointermove', onPointer)
    root.removeEventListener('pointerleave', onPointerLeave)
    document.removeEventListener('visibilitychange', syncMotion)
    reduced.removeEventListener('change', syncMotion)
    renderer.domElement.removeEventListener('webglcontextlost', lost)
    geometries.forEach(geometry => geometry.dispose())
    materials.forEach(material => material.dispose())
    renderer.dispose()
    renderer.domElement.remove()
  }
})
onUnmounted(() => cleanup())
</script>

<template>
  <div ref="shell" class="scene-shell">
    <div class="scene-cross cross-top" aria-hidden="true">+</div>
    <div ref="host" class="system-scene" aria-hidden="true"></div>
    <div v-if="failed" class="scene-fallback schema">
      <span>Applications</span>
      <span>Données</span>
      <span>Redis</span>
      <span>Celery</span>
      <span>Répartiteur</span>
      <span>Infrastructure</span>
      <span>Orchestrateur</span>
      <span>Sécurité</span>
    </div>
    <span v-for="item in labels" v-show="ready" :key="item.id" :ref="el => bindLabel(item.id, el as Element | null)" class="scene-label">{{ item.name }}</span>
    <div class="scene-caption">
      <button v-if="ready" type="button" :aria-pressed="paused" :aria-label="paused ? 'Reprendre l’animation 3D' : 'Mettre en pause l’animation 3D'" @click="toggle">{{ paused ? 'Reprendre ↻' : 'Pause Ⅱ' }}</button>
    </div>
    <div class="scene-cross cross-bottom" aria-hidden="true">+</div>
  </div>
</template>
