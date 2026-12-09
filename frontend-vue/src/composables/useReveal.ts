import { onMounted, onUnmounted } from 'vue'
import gsap from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
gsap.registerPlugin(ScrollTrigger)
export function useReveal() {
 let mm: gsap.MatchMedia | undefined
 onMounted(()=>{
  mm=gsap.matchMedia()
  mm.add('(prefers-reduced-motion: no-preference)',()=>{
   gsap.utils.toArray<HTMLElement>('main .reveal').forEach(el=>{
    gsap.from(el,{y:36,opacity:0,duration:.85,ease:'power3.out',scrollTrigger:{trigger:el,start:'top 94%',once:true}})
   })
   gsap.utils.toArray<HTMLElement>('.line-draw').forEach(el=>gsap.from(el,{scaleX:0,transformOrigin:'left',scrollTrigger:{trigger:el,start:'top 85%',end:'bottom 50%',scrub:1}}))
  })
 })
 onUnmounted(()=>mm?.revert())
}
