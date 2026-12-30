package org.apache.logging.log4j;
public class LogManager { private static final Logger L = new Logger() { }; public static Logger getLogger(String n) { return L; } public static Logger getLogger(Class<?> n) { return L; } public static Logger getLogger() { return L; } }
