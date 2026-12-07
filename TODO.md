# ToDo
 0. Fix semaphore resize bug
 1. Add more texture features
   1. Add selecting samplers
   2. Add mip-maps  
 2. Add PBR material system
   1. Add normal mapping
   2. Add BRDF
   3. Add metallic + roughness + ambient occlusion maps
 3. Add additional colliders
   1. Add box collider
   2. Add sphere collider
 4. Add UI system
 5. Add physics system
 6. Add collision system
 7. Add mesh colliders
 8. Add color grading to tone map node
   1. Add CPU LUT type w/ SlotMap
   2. Add render side LUT (dedicated allocations)
   3. Add LUTs to transfer queue
   4. Add per-frame descriptor set for color grading LUT
   5. Add descriptor set to pipeline
   6. Add updating of descriptor set when LUT changes (in tone map node)
   7. Add binding of descriptor set to tone map node
   8. Add sampling of LUT in tone map node fragment shader
   9. Add reading .cube files
 9. Add audio system
 10. Add gamepad support
 11. Add Poisson Disk PCF with kernel size controlled by shadow quality
 12. Add depth bias settings for shadow mapping
 13. Add camera culling
 14. Add shadow map culling
 15. Add light culling
 16. Add transient texture aliasing system
 17. Add vignette
 18. Add bloom
 19. Add lens flare
 20. Add deferred rendering
 21. Add auto-exposure to tone mapping
 22. Add other input support
 23. Add multiple keyboard support
 24. Add multiple mouse support
 25. Add input translation system
 26. Add custom shadow map shaders to materials
 27. Add transparency
 28. Add resource and dependency support for ECS systems
 29. Add job system
 30. Parallelize individual systems (e.g. rendering, physics)
 31. Parallelize systems within a phase
 32. Parallelize phases
 33. Add localization system
 34. Add VR support
 35. Add TAA