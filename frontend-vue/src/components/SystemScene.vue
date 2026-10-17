<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
const host=ref<HTMLDivElement>(),ready=ref(false),paused=ref(false)
let cleanup=()=>{},syncMotion=()=>{}
function toggle(){paused.value=!paused.value;syncMotion()}
onMounted(async()=>{
 const el=host.value;if(!el)return
 const reduced=window.matchMedia('(prefers-reduced-motion: reduce)')
 let disposed=false
 cleanup=()=>{disposed=true}
 const THREE=await import('three')
 if(disposed)return
 let renderer:InstanceType<typeof THREE.WebGLRenderer>
 try {renderer=new THREE.WebGLRenderer({alpha:true,antialias:devicePixelRatio<2,powerPreference:'low-power'})}catch{return}
 renderer.setPixelRatio(Math.min(devicePixelRatio,1.6));el.appendChild(renderer.domElement)
 const scene=new THREE.Scene(),camera=new THREE.PerspectiveCamera(35,1,.1,100)
 camera.position.set(0,0,8.8)
 const system=new THREE.Group();scene.add(system)
 const geometry=new THREE.IcosahedronGeometry(1.36,1)
 const core=new THREE.Mesh(geometry,new THREE.MeshPhysicalMaterial({color:0x142b40,metalness:.75,roughness:.26,flatShading:true,transparent:true,opacity:.92}))
 system.add(core)
 const edges=new THREE.LineSegments(new THREE.EdgesGeometry(geometry),new THREE.LineBasicMaterial({color:0x4a8ec4,transparent:true,opacity:.8}));system.add(edges)
 const wire=new THREE.LineSegments(new THREE.EdgesGeometry(new THREE.IcosahedronGeometry(1.66,1)),new THREE.LineBasicMaterial({color:0x4a8ec4,transparent:true,opacity:.22}));system.add(wire)
 const light=new THREE.PointLight(0x88cfff,45);light.position.set(-3,4,4);scene.add(light)
 const goldLight=new THREE.PointLight(0xe8a820,25);goldLight.position.set(3,-2,3);scene.add(goldLight,new THREE.AmbientLight(0x7296b2,2))
 const rings:InstanceType<typeof THREE.Group>[]=[]
 for(let i=0;i<3;i++){
  const ring=new THREE.Group();ring.rotation.set(.55+i*.7,.3+i*.65,.1+i*.4)
  const radius=2.04+i*.16
  const orbit=new THREE.Mesh(new THREE.TorusGeometry(radius,.009,6,160),new THREE.MeshBasicMaterial({color:i===1?0xe8a820:0x4a8ec4,transparent:true,opacity:i===1?.7:.38}));ring.add(orbit)
  const bead=new THREE.Mesh(new THREE.SphereGeometry(.052,12,12),new THREE.MeshBasicMaterial({color:i===1?0xffcf62:0x8fcfff}));bead.position.x=radius;ring.add(bead)
  system.add(ring);rings.push(ring)
 }
 const points:number[]=[]
 // Deterministic distribution keeps the constellation stable across reloads.
 for(let i=0;i<170;i++){const a=i*2.39996,r=2.55+(i%19)/11;points.push(Math.cos(a)*r,Math.sin(a)*r,Math.sin(i*.7)*1.7)}
 const pointGeometry=new THREE.BufferGeometry();pointGeometry.setAttribute('position',new THREE.Float32BufferAttribute(points,3))
 system.add(new THREE.Points(pointGeometry,new THREE.PointsMaterial({color:0x8abde0,size:.018,transparent:true,opacity:.6})))
 let visible=true,frame=0,previous=0,elapsed=0,px=0,py=0
 const resize=()=>{const {width,height}=el.getBoundingClientRect();renderer.setSize(width,height,false);camera.aspect=width/height;camera.updateProjectionMatrix();renderer.render(scene,camera)}
 const observer=new ResizeObserver(resize);observer.observe(el)
 const draw=(time:number)=>{
  const dt=previous?Math.min((time-previous)/1000,.04):0;previous=time;elapsed+=dt
  system.rotation.y=elapsed*.095+px*.18;system.rotation.x=Math.sin(elapsed*.15)*.1+py*.1
  core.rotation.y=elapsed*.07;edges.rotation.copy(core.rotation);wire.rotation.y=-elapsed*.06
  rings.forEach((r,i)=>{r.rotation.z+=dt*.055*(i+1)})
  renderer.render(scene,camera);frame=requestAnimationFrame(draw)
 }
 syncMotion=()=>{cancelAnimationFrame(frame);previous=0;if(visible&&!document.hidden&&!reduced.matches&&!paused.value)frame=requestAnimationFrame(draw);else renderer.render(scene,camera)}
 const intersection=new IntersectionObserver(([entry])=>{visible=entry?.isIntersecting??false;syncMotion()},{threshold:.01});intersection.observe(el)
 const pointer=(event:PointerEvent)=>{const box=el.getBoundingClientRect();px=(event.clientX-box.left)/box.width-.5;py=(event.clientY-box.top)/box.height-.5}
 el.addEventListener('pointermove',pointer);document.addEventListener('visibilitychange',syncMotion);reduced.addEventListener('change',syncMotion)
 const lost=(event:Event)=>{event.preventDefault();cancelAnimationFrame(frame);ready.value=false}
 renderer.domElement.addEventListener('webglcontextlost',lost)
 ready.value=true;resize();syncMotion()
 cleanup=()=>{disposed=true;cancelAnimationFrame(frame);observer.disconnect();intersection.disconnect();el.removeEventListener('pointermove',pointer);document.removeEventListener('visibilitychange',syncMotion);reduced.removeEventListener('change',syncMotion);renderer.domElement.removeEventListener('webglcontextlost',lost);scene.traverse(obj=>{const mesh=obj as InstanceType<typeof THREE.Mesh>;mesh.geometry?.dispose();if(mesh.material){const materials=Array.isArray(mesh.material)?mesh.material:[mesh.material];materials.forEach(m=>m.dispose())}});renderer.dispose();renderer.domElement.remove()}
})
onUnmounted(()=>cleanup())
</script>
<template><div class="scene-shell"><div class="scene-cross cross-top" aria-hidden="true">+</div><div ref="host" class="system-scene" aria-hidden="true"></div><div v-if="!ready" class="scene-fallback" aria-hidden="true"><div></div><div></div><div></div><span>C</span></div><div class="scene-label label-a"><i></i>ARCHITECTURE</div><div class="scene-label label-b"><i></i>DONNÉES</div><div class="scene-label label-c"><i></i>INTEROPÉRABILITÉ</div><div class="scene-caption"><span>FIG. 01 — PENSER LE SYSTÈME</span><button v-if="ready" @click="toggle" :aria-pressed="paused" aria-label="Mettre en pause l’animation 3D">{{paused?'Reprendre ↻':'Pause Ⅱ'}}</button></div><div class="scene-cross cross-bottom" aria-hidden="true">+</div></div></template>
