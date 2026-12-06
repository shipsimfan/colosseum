# ToDo
 0. Fix semaphore resize bug
 1. Add PBR material system
 2. Add additional colliders
   1. Add box collider
   2. Add cylinder collider
   3. Add sphere collider
 3. Add UI system
 4. Add physics system
 5. Add collision system
 6. Add more texture features
   1. Add anisotropy
   2. Add selecting samplers
   3. Add mip-maps  
 7. Add color grading to tone map node
   1. Add CPU LUT type w/ SlotMap
   2. Add render side LUT (dedicated allocations)
   3. Add LUTs to transfer queue
   4. Add per-frame descriptor set for color grading LUT
   5. Add descriptor set to pipeline
   6. Add updating of descriptor set when LUT changes (in tone map node)
   7. Add binding of descriptor set to tone map node
   8. Add sampling of LUT in tone map node fragment shader
   9. Add reading .cube files
 8. Add audio system
 9. Add gamepad support
 10. Add Poisson Disk PCF with kernel size controlled by shadow quality
 11. Add depth bias settings for shadow mapping
 12. Add camera culling
 13. Add shadow map culling
 14. Add light culling
 15. Add transient texture aliasing system
 16. Add vignette
 17. Add bloom
 18. Add lens flare
 19. Add deferred rendering
 20. Add auto-exposure to tone mapping
 21. Add other input support
 22. Add multiple keyboard support
 23. Add multiple mouse support
 24. Add input translation system
 25. Add custom shadow map shaders to materials
 26. Add transparency
 27. Add resource and dependency support for ECS systems
 28. Add job system
 29. Parallelize individual systems (e.g. rendering, physics)
 30. Parallelize systems within a phase
 31. Parallelize phases
 32. Add localization system
 33. Add VR support
 34. Add TAA