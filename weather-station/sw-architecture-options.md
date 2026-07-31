# weather station software architecture

The weather station software should contain drivers for the wind/rain sensor and the battery management system. Additionally, it should run a Meshcore node that sends the data periodically. The different architecture options are described below

- extend the meshcore application with C drivers for the BMS and sensors, and C application code
- compile the mesh-core code as a library, create a `meshcore-sys` rust crate with bindings, write sensor and BMS drivers in rust, and implement all as an `embassy` project
- run meshcore code unmodified in one core of the EPS32, and run an `embassy` project containing the rust drivers and application logic in the other, if it is available

