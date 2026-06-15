import { useEffect, useState } from 'react'

export const CustomCursor = () => {
  const [mousePosition, setMousePosition] = useState({ x: 0, y: 0 })
  const [outlinePosition, setOutlinePosition] = useState({ x: 0, y: 0 })
  const [isHovered, setIsHovered] = useState(false)
  const [isGrabbing, setIsGrabbing] = useState(false)

  useEffect(() => {
    // Désactiver sur écrans tactiles
    if (window.matchMedia('(pointer: coarse)').matches) {
      return
    }

    const handleMouseMove = (e: MouseEvent) => {
      setMousePosition({ x: e.clientX, y: e.clientY })
    }

    const handleMouseDown = () => setIsGrabbing(true)
    const handleMouseUp = () => setIsGrabbing(false)

    const handleMouseEnter = () => setIsHovered(true)
    const handleMouseLeave = () => setIsHovered(false)

    document.addEventListener('mousemove', handleMouseMove)
    document.addEventListener('mousedown', handleMouseDown)
    document.addEventListener('mouseup', handleMouseUp)

    // Effet de survol sur les éléments interactifs
    const interactiveElements = document.querySelectorAll('a, button, input, textarea, [role="button"], .hoverable')
    interactiveElements.forEach(el => {
      el.addEventListener('mouseenter', handleMouseEnter)
      el.addEventListener('mouseleave', handleMouseLeave)
    })

    // Animation fluide du cercle
    let animationFrame: number
    const animateOutline = () => {
      setOutlinePosition(prev => ({
        x: prev.x + (mousePosition.x - prev.x) * 0.15,
        y: prev.y + (mousePosition.y - prev.y) * 0.15
      }))
      animationFrame = requestAnimationFrame(animateOutline)
    }
    animationFrame = requestAnimationFrame(animateOutline)

    return () => {
      document.removeEventListener('mousemove', handleMouseMove)
      document.removeEventListener('mousedown', handleMouseDown)
      document.removeEventListener('mouseup', handleMouseUp)
      cancelAnimationFrame(animationFrame)
      
      interactiveElements.forEach(el => {
        el.removeEventListener('mouseenter', handleMouseEnter)
        el.removeEventListener('mouseleave', handleMouseLeave)
      })
    }
  }, [mousePosition])

  // Désactiver sur écrans tactiles
  if (window.matchMedia('(pointer: coarse)').matches) {
    return null
  }

  return (
    <>
      <div
        className={`cc-dt ${isHovered ? 'cc-hv' : ''} ${isGrabbing ? 'cc-gr' : ''}`}
        style={{ left: `${mousePosition.x}px`, top: `${mousePosition.y}px` }}
      />
      <div
        className={`cc-ot ${isHovered ? 'cc-hv' : ''} ${isGrabbing ? 'cc-gr' : ''}`}
        style={{ left: `${outlinePosition.x}px`, top: `${outlinePosition.y}px` }}
      />
    </>
  )
}
